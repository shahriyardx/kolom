/* Kolom core C API. Written by hand; keep in sync with src/ffi.rs. */
#ifndef KOLOM_H
#define KOLOM_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct KolomSession KolomSession;

/* A session using the normal XDG paths. NULL only if the engine failed to start. */
KolomSession *kolom_session_new(void);
/* A session with all files under `root` (tests). */
KolomSession *kolom_session_new_at(const char *root);
void kolom_session_free(KolomSession *session);

/* Feed one typed character (Unicode). `highlighted` is the shown index the
 * user has highlighted. Returns false if Kolom does not take it: give the key
 * to the app. */
bool kolom_key(KolomSession *session, uint32_t ch, size_t highlighted);
/* Backspace inside the open word. Returns false if no word is open. */
bool kolom_backspace(KolomSession *session, bool ctrl);
/* Type candidate `index` (or the selected one if out of range), learn it, end
 * the word. Returns the text; free it with kolom_string_free. */
char *kolom_commit(KolomSession *session, size_t index);
/* Like kolom_commit, but learns nothing. Use in password and private fields. */
char *kolom_commit_private(KolomSession *session, size_t index);
/* Drop the open word. */
void kolom_reset(KolomSession *session);
bool kolom_in_session(const KolomSession *session);

size_t kolom_count(const KolomSession *session);
/* Candidate `i`, or NULL if out of range. Free with kolom_string_free. */
char *kolom_candidate(const KolomSession *session, size_t i);
size_t kolom_selected(const KolomSession *session);
/* The typed English text. Free with kolom_string_free. */
char *kolom_aux(const KolomSession *session);
/* True when there is one suggestion and no list. */
bool kolom_lonely(const KolomSession *session);

bool kolom_horizontal(const KolomSession *session);
bool kolom_enter_commits(const KolomSession *session);

void kolom_string_free(char *s);

#ifdef __cplusplus
}
#endif

#endif
