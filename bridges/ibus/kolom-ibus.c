/* Kolom for ibus: sends keys to kolom-core and shows its suggestions. */
#include "kolom.h"

#include <ibus.h>

/* One session for every app: one learned-words file, one writer. A word
 * belongs to the engine instance it was typed in (`owner`). */
static KolomSession *session;
static IBusEngine *owner;

typedef struct {
  IBusEngine parent;
  IBusLookupTable *table;
} KolomEngine;

typedef struct {
  IBusEngineClass parent;
} KolomEngineClass;

G_DEFINE_TYPE(KolomEngine, kolom_engine, IBUS_TYPE_ENGINE)

static gchar *take(char *s) {
  gchar *out = g_strdup(s ? s : "");
  kolom_string_free(s);
  return out;
}

static gboolean is_open(void) { return session && kolom_in_session(session); }

static gboolean is_private(IBusEngine *engine) {
  guint purpose = 0, hints = 0;
  ibus_engine_get_content_type(engine, &purpose, &hints);
  /* IBUS_INPUT_HINT_PRIVATE is an enum value (ibus >= 1.5.24), not a macro. */
  return purpose == IBUS_INPUT_PURPOSE_PASSWORD || purpose == IBUS_INPUT_PURPOSE_PIN ||
         (hints & IBUS_INPUT_HINT_PRIVATE);
}

static guint highlighted(KolomEngine *k) {
  if (ibus_lookup_table_get_number_of_candidates(k->table) > 0)
    return ibus_lookup_table_get_cursor_pos(k->table);
  return kolom_selected(session);
}

static void clear(IBusEngine *engine) {
  KolomEngine *k = (KolomEngine *)engine;
  if (session) kolom_reset(session);
  ibus_lookup_table_clear(k->table);
  ibus_engine_hide_lookup_table(engine);
  ibus_engine_hide_auxiliary_text(engine);
  /* Send an empty preedit, not only "hide": Qt keeps a hidden preedit and
   * types it on the next focus change. */
  ibus_engine_update_preedit_text_with_mode(engine, ibus_text_new_from_string(""), 0, FALSE,
                                            IBUS_ENGINE_PREEDIT_CLEAR);
}

/* End the word and return its text (learned, unless the field is private). */
static gchar *end_word(IBusEngine *engine, guint index) {
  return take(is_private(engine) ? kolom_commit_private(session, index)
                                 : kolom_commit(session, index));
}

static void commit(IBusEngine *engine, guint index) {
  gchar *text = end_word(engine, index);
  clear(engine);
  ibus_engine_commit_text(engine, ibus_text_new_from_string(text));
  g_free(text);
}

static void commit_highlighted(IBusEngine *engine) {
  if (is_open()) commit(engine, highlighted((KolomEngine *)engine));
}

static void show_preedit(IBusEngine *engine, guint index) {
  gchar *word = take(kolom_candidate(session, index));
  IBusText *text = ibus_text_new_from_string(word);
  ibus_text_append_attribute(text, IBUS_ATTR_TYPE_UNDERLINE, IBUS_ATTR_UNDERLINE_SINGLE, 0, -1);
  /* PREEDIT_COMMIT: ibus types the preedit itself on focus loss and engine switch. */
  ibus_engine_update_preedit_text_with_mode(engine, text, g_utf8_strlen(word, -1), TRUE,
                                            IBUS_ENGINE_PREEDIT_COMMIT);
  g_free(word);
}

static void show(IBusEngine *engine) {
  KolomEngine *k = (KolomEngine *)engine;
  size_t count = kolom_count(session);
  size_t selected = kolom_selected(session);
  ibus_lookup_table_clear(k->table);
  if (!kolom_lonely(session) && count > 0) {
    for (size_t i = 0; i < count; i++) {
      gchar *word = take(kolom_candidate(session, i));
      ibus_lookup_table_append_candidate(k->table, ibus_text_new_from_string(word));
      g_free(word);
    }
    /* No "1." labels: digits are typed as Bangla digits, not used to pick.
     * A space, not "": GNOME Shell shows 1-9 for an empty label. */
    for (guint i = 0; i < ibus_lookup_table_get_page_size(k->table); i++)
      ibus_lookup_table_set_label(k->table, i, ibus_text_new_from_string(" "));
    ibus_lookup_table_set_orientation(k->table, kolom_horizontal(session)
                                                    ? IBUS_ORIENTATION_HORIZONTAL
                                                    : IBUS_ORIENTATION_VERTICAL);
    ibus_lookup_table_set_cursor_pos(k->table, selected);
    ibus_engine_update_lookup_table(engine, k->table, TRUE);
    gchar *aux = take(kolom_aux(session));
    ibus_engine_update_auxiliary_text(engine, ibus_text_new_from_string(aux), aux[0] != '\0');
    g_free(aux);
  } else {
    ibus_engine_hide_lookup_table(engine);
    ibus_engine_hide_auxiliary_text(engine);
  }
  show_preedit(engine, kolom_lonely(session) ? 0 : selected);
}

static gboolean is_modifier(guint keyval) {
  return (keyval >= IBUS_KEY_Shift_L && keyval <= IBUS_KEY_Hyper_R) ||
         keyval == IBUS_KEY_ISO_Level3_Shift || keyval == IBUS_KEY_Mode_switch;
}

static void move(IBusEngine *engine, gboolean forward) {
  KolomEngine *k = (KolomEngine *)engine;
  forward ? ibus_lookup_table_cursor_down(k->table) : ibus_lookup_table_cursor_up(k->table);
  ibus_engine_update_lookup_table(engine, k->table, TRUE);
  show_preedit(engine, highlighted(k));
}

static gboolean process_key_event(IBusEngine *engine, guint keyval, guint keycode, guint state) {
  (void)keycode;
  KolomEngine *k = (KolomEngine *)engine;
  if (!session || (state & IBUS_RELEASE_MASK)) return FALSE;
  if (owner != engine) {
    if (owner && is_open()) clear(owner);
    owner = engine;
  }
  if (is_modifier(keyval)) return FALSE;

  const gboolean ctrl = (state & IBUS_CONTROL_MASK) != 0;
  const gboolean alt_or_super = (state & (IBUS_MOD1_MASK | IBUS_SUPER_MASK | IBUS_MOD4_MASK)) != 0;

  if (is_open() && !alt_or_super) {
    if (keyval == IBUS_KEY_BackSpace) {
      kolom_backspace(session, ctrl);
      is_open() ? show(engine) : clear(engine);
      return TRUE;
    }
    if (!ctrl) {
      if (keyval == IBUS_KEY_Escape) { clear(engine); return TRUE; }
      if (keyval == IBUS_KEY_Return || keyval == IBUS_KEY_KP_Enter) {
        if (kolom_enter_commits(session)) {
          commit_highlighted(engine);
        } else {
          gchar *typed = take(kolom_aux(session));
          clear(engine);
          ibus_engine_commit_text(engine, ibus_text_new_from_string(typed));
          g_free(typed);
        }
        return TRUE;
      }
      if (keyval == IBUS_KEY_space) { commit_highlighted(engine); return FALSE; }
      const gboolean has_list = ibus_lookup_table_get_number_of_candidates(k->table) > 0;
      const gboolean shift = (state & IBUS_SHIFT_MASK) != 0;
      const gboolean forward = keyval == IBUS_KEY_Right || keyval == IBUS_KEY_Down ||
                               (keyval == IBUS_KEY_Tab && !shift);
      const gboolean back = keyval == IBUS_KEY_Left || keyval == IBUS_KEY_Up ||
                            keyval == IBUS_KEY_ISO_Left_Tab || (keyval == IBUS_KEY_Tab && shift);
      if ((forward || back) && has_list) { move(engine, forward); return TRUE; }
    }
  }

  /* Ctrl, Alt and Super shortcuts belong to the app: finish the word first. */
  if (ctrl || alt_or_super) { commit_highlighted(engine); return FALSE; }

  gunichar ch = ibus_keyval_to_unicode(keyval);
  if (ch && kolom_key(session, ch, is_open() ? highlighted(k) : 0)) {
    show(engine);
    return TRUE;
  }
  /* A key Kolom does not take: finish the word and let the app have the key. */
  commit_highlighted(engine);
  return FALSE;
}

static void candidate_clicked(IBusEngine *engine, guint index, guint button, guint state) {
  (void)button; (void)state;
  KolomEngine *k = (KolomEngine *)engine;
  guint page = ibus_lookup_table_get_page_size(k->table);
  guint start = (ibus_lookup_table_get_cursor_pos(k->table) / page) * page;
  if (is_open()) commit(engine, start + index);
}

/* ibus already typed the preedit (PREEDIT_COMMIT): only learn the word. */
static void learn_and_clear(IBusEngine *engine) {
  if (owner == engine && is_open()) g_free(end_word(engine, highlighted((KolomEngine *)engine)));
  clear(engine);
}

static void focus_out(IBusEngine *engine) { learn_and_clear(engine); }
static void disable(IBusEngine *engine) { learn_and_clear(engine); }
static void reset(IBusEngine *engine) { if (owner == engine) clear(engine); }
static void cursor_up(IBusEngine *engine) { if (is_open()) move(engine, FALSE); }
static void cursor_down(IBusEngine *engine) { if (is_open()) move(engine, TRUE); }

static void kolom_engine_init(KolomEngine *k) {
  k->table = ibus_lookup_table_new(9, 0, TRUE, FALSE);
  g_object_ref_sink(k->table);
  if (!session) session = kolom_session_new();
}

static void kolom_engine_destroy(IBusObject *object) {
  KolomEngine *k = (KolomEngine *)object;
  if (owner == (IBusEngine *)k) owner = NULL;
  g_clear_object(&k->table);
  IBUS_OBJECT_CLASS(kolom_engine_parent_class)->destroy(object);
}

static void kolom_engine_class_init(KolomEngineClass *klass) {
  IBUS_OBJECT_CLASS(klass)->destroy = kolom_engine_destroy;
  IBusEngineClass *e = IBUS_ENGINE_CLASS(klass);
  e->process_key_event = process_key_event;
  e->candidate_clicked = candidate_clicked;
  e->focus_out = focus_out;
  e->disable = disable;
  e->reset = reset;
  e->cursor_up = cursor_up;
  e->cursor_down = cursor_down;
}

static void on_disconnected(IBusBus *bus, gpointer data) {
  (void)bus; (void)data;
  ibus_quit();
}

int main(void) {
  ibus_init();
  IBusBus *bus = ibus_bus_new();
  if (!ibus_bus_is_connected(bus)) return 1;
  g_signal_connect(bus, "disconnected", G_CALLBACK(on_disconnected), NULL);
  IBusFactory *factory = ibus_factory_new(ibus_bus_get_connection(bus));
  ibus_factory_add_engine(factory, "kolom", kolom_engine_get_type());
  /* Started by ibus-daemon from the component file (argv: --ibus). */
  ibus_bus_request_name(bus, "org.freedesktop.IBus.Kolom", 0);
  ibus_main();
  return 0;
}
