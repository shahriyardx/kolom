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

/* Keys the bridges pass to kolom_handle. */
typedef enum {
  KOLOM_KEY_CHAR = 0, /* a typed character: pass it in `ch` */
  KOLOM_KEY_SPACE,
  KOLOM_KEY_ENTER,
  KOLOM_KEY_ESCAPE,
  KOLOM_KEY_BACKSPACE,
  KOLOM_KEY_DELETE,
  KOLOM_KEY_TAB, /* Shift+Tab and ISO_Left_Tab: KOLOM_KEY_TAB with KOLOM_SHIFT */
  KOLOM_KEY_LEFT,
  KOLOM_KEY_RIGHT,
  KOLOM_KEY_UP,
  KOLOM_KEY_DOWN,
  KOLOM_KEY_OTHER
} KolomKey;

#define KOLOM_SHIFT 1u
#define KOLOM_CTRL 2u
#define KOLOM_ALT 4u     /* Alt or Super */
#define KOLOM_PRIVATE 8u /* password or private field: learn nothing */

/* Handle one key press. Sets *commit to text to type first ("" for none;
 * free it with kolom_string_free). Returns true if Kolom used the key;
 * false: give the key to the app after typing *commit. Then redraw. */
bool kolom_handle(KolomSession *session, KolomKey key, uint32_t ch, uint32_t flags, char **commit);
/* A click on shown candidate `index`. Returns the text to type. */
char *kolom_pick(KolomSession *session, size_t index, uint32_t flags);
/* End the open word (focus out, input method switch). Returns its text. */
char *kolom_finish(KolomSession *session, uint32_t flags);
/* The underlined text to show in the app ("" for none). */
char *kolom_preedit(const KolomSession *session);

/* Drop the open word. */
void kolom_reset(KolomSession *session);
/* True when Kolom shows something (a word or a list). */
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
/* True when 1-9 pick from the list: show "1".."9" labels. */
bool kolom_number_keys(const KolomSession *session);

void kolom_string_free(char *s);

#ifdef __cplusplus
}
#endif

#endif
