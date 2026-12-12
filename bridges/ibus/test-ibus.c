/* End-to-end test: types through a real ibus-daemon into the Kolom engine. */
#include <ibus.h>
#include <stdio.h>
#include <string.h>

static GString *committed;
static int failures;

static void on_commit(IBusInputContext *ic, IBusText *text, gpointer data) {
  (void)ic; (void)data;
  g_string_append(committed, ibus_text_get_text(text));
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

  printf("%s\n", failures ? "FAILED" : "PASSED");
  return failures ? 1 : 0;
}
