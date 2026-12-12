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

static guint flags(IBusEngine *engine) {
  guint purpose = 0, hints = 0;
  ibus_engine_get_content_type(engine, &purpose, &hints);
  /* IBUS_INPUT_HINT_PRIVATE is an enum value (ibus >= 1.5.24), not a macro. */
  gboolean private = purpose == IBUS_INPUT_PURPOSE_PASSWORD || purpose == IBUS_INPUT_PURPOSE_PIN ||
                     (hints & IBUS_INPUT_HINT_PRIVATE);
  return private ? KOLOM_PRIVATE : 0;
}

static gboolean busy(void) { return session && kolom_in_session(session); }

/* Draw what kolom-core shows now: the list and the underlined word. */
static void show(IBusEngine *engine) {
  KolomEngine *k = (KolomEngine *)engine;
  size_t count = session ? kolom_count(session) : 0;
  ibus_lookup_table_clear(k->table);
  if (count > 0 && !kolom_lonely(session)) {
    ibus_lookup_table_set_page_size(k->table, count);
    for (size_t i = 0; i < count; i++) {
      gchar *word = take(kolom_candidate(session, i));
      ibus_lookup_table_append_candidate(k->table, ibus_text_new_from_string(word));
      /* Labels only when number keys pick. A space, not "": GNOME Shell
       * shows 1-9 for an empty label. */
      gchar *label = kolom_number_keys(session) && i < 9 ? g_strdup_printf("%zu", i + 1) : g_strdup(" ");
      ibus_lookup_table_set_label(k->table, i, ibus_text_new_from_string(label));
      g_free(label);
      g_free(word);
    }
    ibus_lookup_table_set_orientation(k->table, kolom_horizontal(session) ? IBUS_ORIENTATION_HORIZONTAL
                                                                          : IBUS_ORIENTATION_VERTICAL);
    size_t selected = kolom_selected(session);
    ibus_lookup_table_set_cursor_visible(k->table, selected < count);
    if (selected < count) ibus_lookup_table_set_cursor_pos(k->table, selected);
    ibus_engine_update_lookup_table(engine, k->table, TRUE);
    gchar *aux = take(kolom_aux(session));
    ibus_engine_update_auxiliary_text(engine, ibus_text_new_from_string(aux), aux[0] != '\0');
    g_free(aux);
  } else {
    ibus_engine_hide_lookup_table(engine);
    ibus_engine_hide_auxiliary_text(engine);
  }
  gchar *word = session ? take(kolom_preedit(session)) : g_strdup("");
  IBusText *text = ibus_text_new_from_string(word);
  ibus_text_append_attribute(text, IBUS_ATTR_TYPE_UNDERLINE, IBUS_ATTR_UNDERLINE_SINGLE, 0, -1);
  /* PREEDIT_COMMIT: ibus types the preedit itself on focus loss and engine
   * switch. An empty preedit is sent as CLEAR (not only hidden): Qt keeps a
   * hidden preedit and would type it on the next focus change. */
  ibus_engine_update_preedit_text_with_mode(engine, text, g_utf8_strlen(word, -1), word[0] != '\0',
                                            word[0] != '\0' ? IBUS_ENGINE_PREEDIT_COMMIT
                                                             : IBUS_ENGINE_PREEDIT_CLEAR);
  g_free(word);
}

static void clear(IBusEngine *engine) {
  if (session) kolom_reset(session);
  show(engine);
}

static void type_text(IBusEngine *engine, gchar *text) {
  if (text[0] != '\0') ibus_engine_commit_text(engine, ibus_text_new_from_string(text));
  g_free(text);
}

static gboolean is_modifier(guint keyval) {
  return (keyval >= IBUS_KEY_Shift_L && keyval <= IBUS_KEY_Hyper_R) ||
         keyval == IBUS_KEY_ISO_Level3_Shift || keyval == IBUS_KEY_Mode_switch;
}

static gboolean send(IBusEngine *engine, KolomKey kind, guint32 ch, guint f) {
  char *commit = NULL;
  gboolean used = kolom_handle(session, kind, ch, f, &commit);
  type_text(engine, take(commit));
  show(engine);
  return used;
}

static gboolean process_key_event(IBusEngine *engine, guint keyval, guint keycode, guint state) {
  (void)keycode;
  if (!session || (state & IBUS_RELEASE_MASK)) return FALSE;
  if (owner != engine) {
    if (owner && busy()) clear(owner);
    owner = engine;
  }
  if (is_modifier(keyval)) return FALSE;

  guint f = flags(engine);
  if (state & IBUS_SHIFT_MASK) f |= KOLOM_SHIFT;
  if (state & IBUS_CONTROL_MASK) f |= KOLOM_CTRL;
  if (state & (IBUS_MOD1_MASK | IBUS_SUPER_MASK | IBUS_MOD4_MASK)) f |= KOLOM_ALT;

  KolomKey kind = KOLOM_KEY_OTHER;
  guint32 ch = 0;
  switch (keyval) {
  case IBUS_KEY_space: kind = KOLOM_KEY_SPACE; break;
  case IBUS_KEY_Return:
  case IBUS_KEY_KP_Enter: kind = KOLOM_KEY_ENTER; break;
  case IBUS_KEY_Escape: kind = KOLOM_KEY_ESCAPE; break;
  case IBUS_KEY_BackSpace: kind = KOLOM_KEY_BACKSPACE; break;
  case IBUS_KEY_Delete:
  case IBUS_KEY_KP_Delete: kind = KOLOM_KEY_DELETE; break;
  case IBUS_KEY_ISO_Left_Tab: f |= KOLOM_SHIFT; kind = KOLOM_KEY_TAB; break;
  case IBUS_KEY_Tab: kind = KOLOM_KEY_TAB; break;
  case IBUS_KEY_Left: kind = KOLOM_KEY_LEFT; break;
  case IBUS_KEY_Right: kind = KOLOM_KEY_RIGHT; break;
  case IBUS_KEY_Up: kind = KOLOM_KEY_UP; break;
  case IBUS_KEY_Down: kind = KOLOM_KEY_DOWN; break;
  default:
    ch = ibus_keyval_to_unicode(keyval);
    if (ch) kind = KOLOM_KEY_CHAR;
  }
  return send(engine, kind, ch, f);
}

static void candidate_clicked(IBusEngine *engine, guint index, guint button, guint state) {
  (void)button; (void)state;
  type_text(engine, take(kolom_pick(session, index, flags(engine))));
  show(engine);
}

/* ibus already typed the preedit (PREEDIT_COMMIT): only end and learn the word. */
static void learn_and_clear(IBusEngine *engine) {
  if (owner != engine) return;
  if (busy()) g_free(take(kolom_finish(session, flags(engine))));
  clear(engine);
}

static void focus_out(IBusEngine *engine) { learn_and_clear(engine); }
static void disable(IBusEngine *engine) { learn_and_clear(engine); }
static void reset(IBusEngine *engine) { if (owner == engine) clear(engine); }
static void cursor_up(IBusEngine *engine) { if (busy()) send(engine, KOLOM_KEY_UP, 0, flags(engine)); }
static void cursor_down(IBusEngine *engine) { if (busy()) send(engine, KOLOM_KEY_DOWN, 0, flags(engine)); }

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
