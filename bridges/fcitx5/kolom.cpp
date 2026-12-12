// Kolom for fcitx5: sends keys to kolom-core and shows its suggestions.
#include "kolom.h"

#include <fcitx-utils/key.h>
#include <fcitx-utils/trackableobject.h>
#include <fcitx/addonfactory.h>
#include <fcitx/addoninstance.h>
#include <fcitx/addonmanager.h>
#include <fcitx/candidatelist.h>
#include <fcitx/globalconfig.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputmethodengine.h>
#include <fcitx/inputpanel.h>
#include <fcitx/instance.h>
#include <fcitx/text.h>
#include <fcitx/userinterface.h>

#include <memory>
#include <string>

namespace {

// Copy a string from kolom-core and free the original.
std::string take(char *s) {
  std::string out = s ? s : "";
  kolom_string_free(s);
  return out;
}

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

  // Focus moved away or the user switched input method: type the open word
  // instead of losing it.
  void deactivate(const fcitx::InputMethodEntry &,
                  fcitx::InputContextEvent &event) override {
    commitHighlighted(event.inputContext());
  }

  void reset(const fcitx::InputMethodEntry &,
             fcitx::InputContextEvent &event) override {
    clear(event.inputContext());
  }

  void commitCandidate(fcitx::InputContext *ic, size_t index) {
    ic->commitString(take(kolom_commit(session_, index)));
    clear(ic);
  }

private:
  bool open() const { return session_ && kolom_in_session(session_); }

  size_t highlighted(fcitx::InputContext *ic) const {
    auto list = std::dynamic_pointer_cast<fcitx::CommonCandidateList>(
        ic->inputPanel().candidateList());
    int i = list ? list->globalCursorIndex() : -1;
    return i >= 0 ? static_cast<size_t>(i) : kolom_selected(session_);
  }

  void commitHighlighted(fcitx::InputContext *ic) {
    if (open()) {
      commitCandidate(ic, highlighted(ic));
    }
  }

  void clear(fcitx::InputContext *ic) {
    if (session_) {
      kolom_reset(session_);
    }
    ic->inputPanel().reset();
    ic->updatePreedit();
    ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
  }

  void showPreedit(fcitx::InputContext *ic, size_t index) {
    fcitx::Text preedit(take(kolom_candidate(session_, index)),
                        fcitx::TextFormatFlag::Underline);
    preedit.setCursor(preedit.textLength());
    if (ic->capabilityFlags().test(fcitx::CapabilityFlag::Preedit)) {
      ic->inputPanel().setClientPreedit(preedit);
    } else {
      ic->inputPanel().setPreedit(preedit);
    }
    ic->updatePreedit();
  }

  void show(fcitx::InputContext *ic) {
    auto &panel = ic->inputPanel();
    panel.reset();
    const size_t count = kolom_count(session_);
    const size_t selected = kolom_selected(session_);
    if (!kolom_lonely(session_) && count > 0) {
      auto aux = take(kolom_aux(session_));
      if (!aux.empty()) {
        panel.setAuxUp(fcitx::Text(aux));
      }
      auto list = std::make_unique<fcitx::CommonCandidateList>();
      list->setPageSize(instance_->globalConfig().defaultPageSize());
      list->setLayoutHint(kolom_horizontal(session_)
                              ? fcitx::CandidateLayoutHint::Horizontal
                              : fcitx::CandidateLayoutHint::Vertical);
      list->setCursorPositionAfterPaging(
          fcitx::CursorPositionAfterPaging::ResetToFirst);
      for (size_t i = 0; i < count; i++) {
        list->append<KolomCandidate>(this, take(kolom_candidate(session_, i)), i);
      }
      list->setPage(static_cast<int>(selected) / list->pageSize());
      list->setGlobalCursorIndex(static_cast<int>(selected));
      panel.setCandidateList(std::move(list));
    }
    showPreedit(ic, selected);
    ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
  }

  fcitx::Instance *instance_;
  KolomSession *session_;
  fcitx::TrackableObjectReference<fcitx::InputContext> owner_;
};

void KolomCandidate::select(fcitx::InputContext *ic) const {
  engine_->commitCandidate(ic, index_);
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

  // Shift, Ctrl and friends on their own do nothing.
  if (key.isModifier()) {
    if (open()) {
      event.filterAndAccept();
    }
    return;
  }

  if (open()) {
    if (key.check(FcitxKey_BackSpace) ||
        key.check(FcitxKey_BackSpace, fcitx::KeyState::Ctrl)) {
      kolom_backspace(session_, key.states().test(fcitx::KeyState::Ctrl));
      open() ? show(ic) : clear(ic);
      return event.filterAndAccept();
    }
    if (key.check(FcitxKey_Escape)) {
      clear(ic);
      return event.filterAndAccept();
    }
    if (key.check(FcitxKey_Return) || key.check(FcitxKey_KP_Enter)) {
      if (kolom_enter_commits(session_)) {
        commitHighlighted(ic);
      } else {
        auto typed = take(kolom_aux(session_));
        clear(ic);
        ic->commitString(typed);
      }
      return event.filterAndAccept();
    }
    if (key.check(FcitxKey_space)) {
      commitHighlighted(ic);
      return; // the space itself goes to the app
    }
    auto list = ic->inputPanel().candidateList();
    const bool forward = key.check(FcitxKey_Right) || key.check(FcitxKey_Down) ||
                         key.check(FcitxKey_Tab);
    const bool back = key.check(FcitxKey_Left) || key.check(FcitxKey_Up) ||
                      key.check(FcitxKey_ISO_Left_Tab, fcitx::KeyState::Shift);
    if ((forward || back) && list && list->toCursorMovable()) {
      forward ? list->toCursorMovable()->nextCandidate()
              : list->toCursorMovable()->prevCandidate();
      showPreedit(ic, highlighted(ic));
      ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
      return event.filterAndAccept();
    }
  }

  // Ctrl, Alt and Super shortcuts belong to the app: finish the word first.
  if (key.states().testAny(fcitx::KeyStates{fcitx::KeyState::Ctrl,
                                            fcitx::KeyState::Alt,
                                            fcitx::KeyState::Super})) {
    commitHighlighted(ic);
    return;
  }

  const uint32_t ch = fcitx::Key::keySymToUnicode(key.sym());
  if (ch && kolom_key(session_, ch, open() ? highlighted(ic) : 0)) {
    show(ic);
    return event.filterAndAccept();
  }

  // A key Kolom does not take: finish the word and let the app have the key.
  commitHighlighted(ic);
}

class KolomFactory : public fcitx::AddonFactory {
public:
  fcitx::AddonInstance *create(fcitx::AddonManager *manager) override {
    return new KolomEngine(manager->instance());
  }
};

} // namespace

FCITX_ADDON_FACTORY(KolomFactory);
