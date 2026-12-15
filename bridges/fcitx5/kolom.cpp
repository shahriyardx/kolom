// Kolom for fcitx5: sends keys to kolom-core and shows its suggestions.
#include "kolom.h"

#include <fcitx-config/configuration.h>
#include <fcitx-config/option.h>

#include <fcitx-utils/key.h>
#include <fcitx-utils/trackableobject.h>
#include <fcitx/addonfactory.h>
#include <fcitx/addoninstance.h>
#include <fcitx/addonmanager.h>
#include <fcitx/candidatelist.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputmethodengine.h>
#include <fcitx/inputpanel.h>
#include <fcitx/instance.h>
#include <fcitx/text.h>
#include <fcitx/userinterface.h>

#include <memory>
#include <string>
#include <vector>

namespace {

// Copy a string from kolom-core and free the original.
std::string take(char *s) {
  std::string out = s ? s : "";
  kolom_string_free(s);
  return out;
}

FCITX_CONFIGURATION(KolomConfig,
                    fcitx::ExternalOption settings{this, "KolomSettings", "Kolom settings",
                                                   "kolom-settings"};);

class KolomEngine;

class KolomCandidate : public fcitx::CandidateWord {
public:
  KolomCandidate(KolomEngine *engine, std::string text, size_t index)
      : CandidateWord(fcitx::Text(std::move(text))), engine_(engine),
        index_(index) {}
  void select(fcitx::InputContext *ic) const override;

private:
  KolomEngine *engine_;
  size_t index_;
};

class KolomEngine final : public fcitx::InputMethodEngine {
public:
  explicit KolomEngine(fcitx::Instance *instance)
      : instance_(instance), session_(kolom_session_new()) {}
  ~KolomEngine() override { kolom_session_free(session_); }

  void keyEvent(const fcitx::InputMethodEntry &, fcitx::KeyEvent &event) override;

  void deactivate(const fcitx::InputMethodEntry &,
                  fcitx::InputContextEvent &event) override {
    auto *ic = event.inputContext();
    if (owner_.isValid() && owner_.get() != ic) {
      return; // the open word belongs to another app
    }
    if (busy()) {
      auto text = take(kolom_finish(session_, flags(ic)));
      // On focus out with a client preedit, fcitx5 has already typed the
      // preedit (fcitx/event.h, InputContextFocusOut): only learn it.
      const bool appTyped =
          event.type() != fcitx::EventType::InputContextSwitchInputMethod &&
          ic->capabilityFlags().test(fcitx::CapabilityFlag::Preedit);
      if (!appTyped && !text.empty()) {
        ic->commitString(text);
      }
    }
    clear(ic);
  }

  void reset(const fcitx::InputMethodEntry &,
             fcitx::InputContextEvent &event) override {
    if (!owner_.isValid() || owner_.get() == event.inputContext()) {
      clear(event.inputContext());
    }
  }

  // fcitx5's Configure button opens the Kolom settings app.
  const fcitx::Configuration *getConfig() const override { return &config_; }

  void pick(fcitx::InputContext *ic, size_t index) {
    auto text = take(kolom_pick(session_, index, flags(ic)));
    if (!text.empty()) {
      ic->commitString(text);
    }
    show(ic);
  }

  // Password and private fields: Kolom learns nothing there.
  static uint32_t flags(fcitx::InputContext *ic) {
    return ic->capabilityFlags().testAny(
               fcitx::CapabilityFlag::PasswordOrSensitive)
               ? KOLOM_PRIVATE
               : 0;
  }

private:
  bool busy() const { return session_ && kolom_in_session(session_); }

  void clear(fcitx::InputContext *ic) {
    if (session_) {
      kolom_reset(session_);
    }
    show(ic);
  }

  // Draw what kolom-core shows now: the list and the underlined word.
  void show(fcitx::InputContext *ic) {
    auto &panel = ic->inputPanel();
    panel.reset();
    const size_t count = session_ ? kolom_count(session_) : 0;
    if (count > 0 && !kolom_lonely(session_)) {
      auto aux = take(kolom_aux(session_));
      if (!aux.empty()) {
        panel.setAuxUp(fcitx::Text(aux));
      }
      auto list = std::make_unique<fcitx::CommonCandidateList>();
      list->setPageSize(static_cast<int>(count));
      // Labels only when number keys pick; otherwise digits type Bangla digits.
      // The space keeps "1" off the word: fcitx5 draws them touching.
      std::vector<std::string> labels(count, "");
      if (kolom_number_keys(session_)) {
        for (size_t i = 0; i < count && i < 9; i++) labels[i] = std::to_string(i + 1) + " ";
      }
      list->setLabels(labels);
      list->setLayoutHint(kolom_horizontal(session_)
                              ? fcitx::CandidateLayoutHint::Horizontal
                              : fcitx::CandidateLayoutHint::Vertical);
      // kolom-core owns the highlight: paging must not move it.
      list->setCursorPositionAfterPaging(
          fcitx::CursorPositionAfterPaging::DonotChange);
      for (size_t i = 0; i < count; i++) {
        list->append<KolomCandidate>(this, take(kolom_candidate(session_, i)), i);
      }
      const size_t selected = kolom_selected(session_);
      if (selected < count) {
        list->setGlobalCursorIndex(static_cast<int>(selected));
      }
      panel.setCandidateList(std::move(list));
    }
    auto preeditText = session_ ? take(kolom_preedit(session_)) : std::string();
    if (!preeditText.empty()) {
      fcitx::Text preedit(preeditText, fcitx::TextFormatFlag::Underline);
      preedit.setCursor(preedit.textLength());
      if (ic->capabilityFlags().test(fcitx::CapabilityFlag::Preedit)) {
        panel.setClientPreedit(preedit);
      } else {
        panel.setPreedit(preedit);
      }
    }
    ic->updatePreedit();
    ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
  }

  fcitx::Instance *instance_;
  KolomSession *session_;
  KolomConfig config_;
  fcitx::TrackableObjectReference<fcitx::InputContext> owner_;
};

void KolomCandidate::select(fcitx::InputContext *ic) const {
  engine_->pick(ic, index_);
}

void KolomEngine::keyEvent(const fcitx::InputMethodEntry &,
                           fcitx::KeyEvent &event) {
  if (event.isRelease() || !session_) {
    return;
  }
  auto *ic = event.inputContext();
  // One session serves all apps: a word belongs to the app it was typed in.
  if (owner_.isValid() && owner_.get() != ic) {
    clear(owner_.get());
  }
  owner_ = ic->watch();

  const auto key = event.key();
  if (key.isModifier()) {
    return; // Shift, Ctrl and friends on their own: the app sees them
  }
  uint32_t f = flags(ic);
  const auto states = key.states();
  if (states.test(fcitx::KeyState::Shift)) f |= KOLOM_SHIFT;
  if (states.test(fcitx::KeyState::Ctrl)) f |= KOLOM_CTRL;
  if (states.testAny(fcitx::KeyStates{fcitx::KeyState::Alt, fcitx::KeyState::Super})) f |= KOLOM_ALT;

  KolomKey kind = KOLOM_KEY_OTHER;
  uint32_t ch = 0;
  switch (key.sym()) {
  case FcitxKey_space: kind = KOLOM_KEY_SPACE; break;
  case FcitxKey_Return:
  case FcitxKey_KP_Enter: kind = KOLOM_KEY_ENTER; break;
  case FcitxKey_Escape: kind = KOLOM_KEY_ESCAPE; break;
  case FcitxKey_BackSpace: kind = KOLOM_KEY_BACKSPACE; break;
  case FcitxKey_Delete:
  case FcitxKey_KP_Delete: kind = KOLOM_KEY_DELETE; break;
  case FcitxKey_ISO_Left_Tab: f |= KOLOM_SHIFT; kind = KOLOM_KEY_TAB; break;
  case FcitxKey_Tab: kind = KOLOM_KEY_TAB; break;
  case FcitxKey_Left: kind = KOLOM_KEY_LEFT; break;
  case FcitxKey_Right: kind = KOLOM_KEY_RIGHT; break;
  case FcitxKey_Up: kind = KOLOM_KEY_UP; break;
  case FcitxKey_Down: kind = KOLOM_KEY_DOWN; break;
  default:
    ch = fcitx::Key::keySymToUnicode(key.sym());
    if (ch) kind = KOLOM_KEY_CHAR;
  }

  char *commit = nullptr;
  const bool used = kolom_handle(session_, kind, ch, f, &commit);
  auto text = take(commit);
  if (!text.empty()) {
    ic->commitString(text);
  }
  show(ic);
  if (used) {
    event.filterAndAccept();
  }
}

class KolomFactory : public fcitx::AddonFactory {
public:
  fcitx::AddonInstance *create(fcitx::AddonManager *manager) override {
    return new KolomEngine(manager->instance());
  }
};

} // namespace

FCITX_ADDON_FACTORY(KolomFactory);
