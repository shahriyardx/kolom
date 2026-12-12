/* Checks the C header matches the library: type a word from C. */
#define _DEFAULT_SOURCE
#include "kolom.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
  char root[] = "/tmp/kolom-c-smoke-XXXXXX";
  if (!mkdtemp(root)) return 1;
  KolomSession *s = kolom_session_new_at(root);
  assert(s);
  char *commit = NULL;
  for (const char *c = "proshno"; *c; c++) {
    assert(kolom_handle(s, KOLOM_KEY_CHAR, (uint32_t)*c, 0, &commit));
    assert(commit && commit[0] == '\0');
    kolom_string_free(commit);
  }
  assert(kolom_in_session(s));
  assert(kolom_count(s) > 1);
  char *pre = kolom_preedit(s);
  assert(strcmp(pre, "প্রশ্ন") == 0);
  kolom_string_free(pre);
  assert(kolom_candidate(s, 999) == NULL);
  assert(!kolom_handle(s, KOLOM_KEY_SPACE, 0, 0, &commit));
  assert(strcmp(commit, "প্রশ্ন") == 0);
  kolom_string_free(commit);
  /* The next-word list may show: Escape closes it. */
  kolom_handle(s, KOLOM_KEY_ESCAPE, 0, 0, &commit);
  kolom_string_free(commit);
  assert(!kolom_in_session(s));
  kolom_session_free(s);
  puts("c_api_smoke: ok");
  return 0;
}
