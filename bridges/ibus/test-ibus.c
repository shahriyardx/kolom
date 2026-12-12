/* End-to-end test: types through a real ibus-daemon into the Kolom engine. */
#include <ibus.h>
#include <stdio.h>
#include <string.h>

static GString *committed;
static GString *last_preedit; /* what a client like Qt keeps, even when hidden */
static GString *first_label;  /* label of the first candidate in the last list */
static int failures;

static void on_commit(IBusInputContext *ic, IBusText *text, gpointer data) {
  (void)ic; (void)data;
  g_string_append(committed, ibus_text_get_text(text));
}

static void on_preedit(IBusInputContext *ic, IBusText *text, guint cursor, gboolean visible, gpointer data) {
  (void)ic; (void)cursor; (void)visible; (void)data;
  g_string_assign(last_preedit, ibus_text_get_text(text));
}

static void on_table(IBusInputContext *ic, IBusLookupTable *table, gboolean visible, gpointer data) {
  (void)ic; (void)visible; (void)data;
  IBusText *label = ibus_lookup_table_get_label(table, 0);
  g_string_assign(first_label, label ? ibus_text_get_text(label) : "(none)");
}

static void settle(void) {
  for (int i = 0; i < 50; i++) {
    while (g_main_context_iteration(NULL, FALSE)) {}
    g_usleep(4000);
  }
}

/* Types `keys`; '\b' is BackSpace, '\e' Escape, '\n' Return. Returns how many keys the engine took. */
static int type(IBusInputContext *ic, const char *keys, guint state) {
  int taken = 0;
  for (const char *k = keys; *k; k++) {
    guint keyval = *k == '\b' ? IBUS_KEY_BackSpace : *k == '\x1b' ? IBUS_KEY_Escape
                 : *k == '\n' ? IBUS_KEY_Return : (guint)(unsigned char)*k;
    taken += ibus_input_context_process_key_event(ic, keyval, 0, state);
    ibus_input_context_process_key_event(ic, keyval, 0, state | IBUS_RELEASE_MASK);
  }
  settle();
  return taken;
}

static void expect(const char *name, const char *want) {
  if (strcmp(committed->str, want) != 0) {
    printf("FAIL %s: want \"%s\", got \"%s\"\n", name, want, committed->str);
    failures++;
  } else {
    printf("ok   %s\n", name);
  }
  g_string_truncate(committed, 0);
}

static IBusInputContext *context(IBusBus *bus, const char *name) {
  IBusInputContext *ic = ibus_bus_create_input_context(bus, name);
  g_signal_connect(ic, "commit-text", G_CALLBACK(on_commit), NULL);
  g_signal_connect(ic, "update-preedit-text", G_CALLBACK(on_preedit), NULL);
  g_signal_connect(ic, "update-lookup-table", G_CALLBACK(on_table), NULL);
  ibus_input_context_set_capabilities(ic, IBUS_CAP_PREEDIT_TEXT | IBUS_CAP_FOCUS | IBUS_CAP_LOOKUP_TABLE);
  ibus_input_context_focus_in(ic);
  settle();
  return ic;
}

int main(void) {
  ibus_init();
  IBusBus *bus = ibus_bus_new();
  if (!ibus_bus_is_connected(bus)) { puts("FAIL no ibus-daemon"); return 1; }
  committed = g_string_new("");
  last_preedit = g_string_new("");
  first_label = g_string_new("");
  /* Desktops select the engine globally; ibus then starts it. */
  if (!ibus_bus_set_global_engine(bus, "kolom")) { puts("FAIL could not select kolom"); return 1; }
  IBusInputContext *ic = context(bus, "test-a");
  /* Wait until the engine process is up and takes keys. */
  for (int i = 0; i < 100 && !ibus_input_context_process_key_event(ic, 'a', 0, 0); i++) g_usleep(50000);
  ibus_input_context_process_key_event(ic, IBUS_KEY_Escape, 0, 0);
  settle();
  g_string_truncate(committed, 0);

  /* space commits the word; the space itself is not taken (the app types it) */
  int taken = type(ic, "ami ", 0);
  expect("ami then space", "আমি");
  if (taken != 3) { printf("FAIL space should pass (taken %d of 4)\n", taken); failures++; }

  type(ic, "manush ", 0);
  expect("emoji-first word gives the word", "মানুষ");

  type(ic, "ami\x1b", 0);
  expect("escape drops the word", "");
  /* Qt keeps the last preedit even when it is hidden, and types it on focus
   * out: after Escape the client's preedit must be empty, not just hidden. */
  if (last_preedit->len != 0) {
    printf("FAIL dropped word leaves no preedit: \"%s\"\n", last_preedit->str);
    failures++;
  } else {
    printf("ok   dropped word leaves no preedit\n");
  }

  /* No number labels: GNOME Shell shows 1-9 for an empty label. */
  type(ic, "proshno", 0);
  if (strcmp(first_label->str, " ") != 0) {
    printf("FAIL no number labels: first label \"%s\"\n", first_label->str);
    failures++;
  } else {
    printf("ok   no number labels\n");
  }
  type(ic, "\x1b", 0);

  type(ic, "ami\n", 0);
  expect("enter types the word", "আমি");

  type(ic, "amr", 0);
  type(ic, "\b", IBUS_SHIFT_MASK);
  type(ic, "i ", 0);
  expect("shift backspace", "আমি");

  type(ic, "ami", 0);
  ibus_input_context_process_key_event(ic, IBUS_KEY_Home, 0, 0);
  settle();
  expect("unknown key commits and passes", "আমি");

  type(ic, "ami", 0);
  ibus_input_context_focus_out(ic);
  settle();
  expect("focus out types the word once", "আমি");
  ibus_input_context_focus_in(ic);
  settle();

  type(ic, "ami", 0);
  type(ic, " ", IBUS_SHIFT_MASK);
  expect("shift space types english", "ami");

  type(ic, "\\Hello ", 0);
  expect("backslash english word", "Hello");

  type(ic, "ami ", 0);
  expect("space still types the word", "আমি");
  ibus_input_context_process_key_event(ic, IBUS_KEY_Tab, 0, 0);
  type(ic, " ", 0);
  if (g_utf8_strlen(committed->str, -1) < 1) { puts("FAIL next word typed"); failures++; } else { puts("ok   next word typed"); }
  g_string_truncate(committed, 0);
  ibus_input_context_process_key_event(ic, IBUS_KEY_Escape, 0, 0);
  settle();

  type(ic, "ami ", 0);
  g_string_truncate(committed, 0);
  ibus_input_context_focus_out(ic);
  settle();
  expect("focus out with next list types nothing", "");
  ibus_input_context_focus_in(ic);
  settle();

  /* learning: pick the third word with Right twice, then space */
  type(ic, "proshno", 0);
  ibus_input_context_process_key_event(ic, IBUS_KEY_Right, 0, 0);
  ibus_input_context_process_key_event(ic, IBUS_KEY_Right, 0, 0);
  type(ic, " ", 0);
  expect("pick third word", "পরশন");

  /* a second app sees what the first learned */
  IBusInputContext *ic2 = context(bus, "test-b");
  type(ic2, "proshno ", 0);
  expect("two contexts share learning", "পরশন");

  type(ic2, "proshno", 0);
  ibus_input_context_process_key_event(ic2, IBUS_KEY_Delete, 0, IBUS_CONTROL_MASK);
  type(ic2, " ", 0);
  expect("ctrl delete forgets a pick", "প্রশ্ন");

  /* password field: types, learns nothing */
  ibus_input_context_set_content_type(ic2, IBUS_INPUT_PURPOSE_PASSWORD, 0);
  type(ic2, "bhalo", 0);
  ibus_input_context_process_key_event(ic2, IBUS_KEY_Right, 0, 0);
  type(ic2, " ", 0);
  const char *pw = g_strdup(committed->str);
  g_string_truncate(committed, 0);
  ibus_input_context_set_content_type(ic2, IBUS_INPUT_PURPOSE_FREE_FORM, 0);
  type(ic2, "bhalo ", 0);
  if (strcmp(pw, committed->str) == 0) {
    printf("FAIL password field learns nothing: \"%s\" was learned\n", pw);
    failures++;
  } else {
    printf("ok   password field learns nothing\n");
  }
  g_string_truncate(committed, 0);

  /* private hint (incognito fields): types, learns nothing */
  ibus_input_context_set_content_type(ic2, IBUS_INPUT_PURPOSE_FREE_FORM, IBUS_INPUT_HINT_PRIVATE);
  type(ic2, "kotha", 0);
  ibus_input_context_process_key_event(ic2, IBUS_KEY_Right, 0, 0);
  type(ic2, " ", 0);
  gchar *priv = g_strdup(committed->str);
  g_string_truncate(committed, 0);
  ibus_input_context_set_content_type(ic2, IBUS_INPUT_PURPOSE_FREE_FORM, 0);
  type(ic2, "kotha ", 0);
  if (strcmp(priv, committed->str) == 0) {
    printf("FAIL private hint learns nothing: \"%s\" was learned\n", priv);
    failures++;
  } else {
    printf("ok   private hint learns nothing\n");
  }
  g_free(priv);
  g_string_truncate(committed, 0);

  printf("%s\n", failures ? "FAILED" : "PASSED");
  return failures ? 1 : 0;
}
