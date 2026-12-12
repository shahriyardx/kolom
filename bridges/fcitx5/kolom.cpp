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
#include <fcitx/globalconfig.h>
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
    if (!open()) {
      return clear(ic);
    }
    // The user switched input method: type the open word ourselves.
    // On focus out with a client preedit, fcitx5 has already typed the
    // preedit (fcitx/event.h, InputContextFocusOut): typing it again would
    // double the word, so only learn it.
    if (event.type() != fcitx::EventType::InputContextSwitchInputMethod &&
        ic->capabilityFlags().test(fcitx::CapabilityFlag::Preedit)) {
      commitText(ic, highlighted(ic));
      return clear(ic);
    }
    commitHighlighted(ic);
  }

  void reset(const fcitx::InputMethodEntry &,
             fcitx::InputContextEvent &event) override {
    clear(event.inputContext());
  }

  // End the word and return its text. Password and private fields learn
  // nothing, so nothing typed there is saved to disk.
  std::string commitText(fcitx::InputContext *ic, size_t index) {
    const bool isPrivate = ic->capabilityFlags().testAny(
        fcitx::CapabilityFlag::PasswordOrSensitive);
    return take(isPrivate ? kolom_commit_private(session_, index)
                          : kolom_commit(session_, index));
  }

  // fcitx5's Configure button opens the Kolom settings app.
  const fcitx::Configuration *getConfig() const override { return &config_; }

  void commitCandidate(fcitx::InputContext *ic, size_t index) {
    ic->commitString(commitText(ic, index));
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
      // No "1." labels: digits are typed as Bangla digits, not used to pick.
      list->setLabels(std::vector<std::string>(list->pageSize(), ""));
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
  KolomConfig config_;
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

  // Compare the key itself, not its exact modifiers: Avro typists often
  // still hold Shift (for T, D, N, O) when they press Backspace or Enter.
  const auto sym = key.sym();
  const bool ctrl = key.states().test(fcitx::KeyState::Ctrl);
  const bool altOrSuper = key.states().testAny(
      fcitx::KeyStates{fcitx::KeyState::Alt, fcitx::KeyState::Super});

  if (open() && !altOrSuper) {
    if (sym == FcitxKey_BackSpace) {
      kolom_backspace(session_, ctrl);
      open() ? show(ic) : clear(ic);
      return event.filterAndAccept();
    }
    if (!ctrl) {
      if (sym == FcitxKey_Escape) {
        clear(ic);
        return event.filterAndAccept();
      }
      if (sym == FcitxKey_Return || sym == FcitxKey_KP_Enter) {
        if (kolom_enter_commits(session_)) {
          commitHighlighted(ic);
        } else {
          auto typed = take(kolom_aux(session_));
          clear(ic);
          ic->commitString(typed);
        }
        return event.filterAndAccept();
      }
      if (sym == FcitxKey_space) {
        commitHighlighted(ic);
        return; // the space itself goes to the app
      }
      auto list = ic->inputPanel().candidateList();
      const bool shift = key.states().test(fcitx::KeyState::Shift);
      const bool forward = sym == FcitxKey_Right || sym == FcitxKey_Down ||
                           (sym == FcitxKey_Tab && !shift);
      const bool back = sym == FcitxKey_Left || sym == FcitxKey_Up ||
                        sym == FcitxKey_ISO_Left_Tab ||
                        (sym == FcitxKey_Tab && shift);
      if ((forward || back) && list && list->toCursorMovable()) {
        forward ? list->toCursorMovable()->nextCandidate()
                : list->toCursorMovable()->prevCandidate();
        showPreedit(ic, highlighted(ic));
        ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        return event.filterAndAccept();
      }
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
