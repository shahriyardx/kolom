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
  for (const char *c = "proshno"; *c; c++) assert(kolom_key(s, (uint32_t)*c, kolom_selected(s)));
  assert(kolom_in_session(s));
  assert(kolom_count(s) > 1);
  char *first = kolom_candidate(s, kolom_selected(s));
  assert(first && strcmp(first, "প্রশ্ন") == 0);
  kolom_string_free(first);
  assert(kolom_candidate(s, 999) == NULL);
  char *text = kolom_commit(s, kolom_selected(s));
  assert(strcmp(text, "প্রশ্ন") == 0);
  kolom_string_free(text);
  assert(!kolom_in_session(s));
  kolom_session_free(s);
  puts("c_api_smoke: ok");
  return 0;
}
