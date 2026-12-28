"""The anchored edits of `20-fingerprint/media/licence-requests.patch`: a licence request of Widevine names the program
that asks and whether Google vouches for it. A page needs no video to get one and can send it to a licence server only
to learn who its visitor is; anti.bot does since 2026-12. No signature is imitated here. The request simply waits until
the keys are in a video or audio element that has something to play, as they are wherever protected media is really
played; Widevine's first question, for the certificate of the service, says nothing and goes out at once (ADR 0026)."""

PATCH = "luzarix/20-fingerprint/media/licence-requests.patch"

FOLDER = "third_party/blink/renderer/modules/encryptedmedia/"
EVENT = ("  event->SetTarget(this);\n"
         "  async_event_queue_->EnqueueEvent(FROM_HERE, *event);\n"
         "}\n\n"
         "void MediaKeySession::OnSessionClosed(")
ASKS = ("// Luzarix: a request for a licence, not the one for the service's\n"
        "// certificate: the first field of Widevine's message is its type.\n"
        "static bool AsksForLicence(const String& key_system,\n"
        "                           base::span<const uint8_t> message) {\n"
        '  return key_system == "com.widevine.alpha" && message.size() > 2 &&\n'
        "         message[0] == 0x08 && message[1] == 0x01;\n"
        "}\n\n")

EDITS = {
    FOLDER + "media_key_session.h": [
        ("  void RemoveTask(ContentDecryptionModuleResult*);\n",
         "  void RemoveTask(ContentDecryptionModuleResult*);\n\n"
         "  // Luzarix: licence requests wait for media that needs the licence.\n"
         "  void HandOverRequests(TimerBase*);\n"),
        ("  HeapTaskRunnerTimer<MediaKeySession> action_timer_;\n",
         "  HeapTaskRunnerTimer<MediaKeySession> action_timer_;\n\n"
         "  HeapDeque<Member<Event>> kept_requests_;             // Luzarix\n"
         "  HeapTaskRunnerTimer<MediaKeySession> kept_timer_;    // Luzarix\n"),
        ("class DOMException;\n", "class DOMException;\nclass Event;\n"),
    ],
    FOLDER + "media_key_session.cc": [
        ("// Checks that |sessionId| looks correct and returns whether all checks pass.\n",
         ASKS + "// Checks that |sessionId| looks correct and returns whether all checks pass.\n"),
        ("          &MediaKeySession::ActionTimerFired) {\n",
         "          &MediaKeySession::ActionTimerFired),\n"
         "      kept_timer_(\n"
         "          execution_context->GetTaskRunner(TaskType::kMediaElementEvent),\n"
         "          this,\n"
         "          &MediaKeySession::HandOverRequests) {\n"),
        (EVENT,
         "  event->SetTarget(this);\n"
         "  // Luzarix: see HandOverRequests().\n"
         "  if (!kept_requests_.empty() ||\n"
         "      AsksForLicence(config_.key_system, message)) {\n"
         "    kept_requests_.push_back(event);\n"
         "    HandOverRequests(nullptr);\n"
         "    return;\n"
         "  }\n"
         "  async_event_queue_->EnqueueEvent(FROM_HERE, *event);\n"
         "}\n\n"
         "// Luzarix: a licence request names this program and who vouches for it. A\n"
         "// page gets it once media waits for the licence, not to learn who visits.\n"
         "void MediaKeySession::HandOverRequests(TimerBase*) {\n"
         "  if (!is_closed_ && !(media_keys_ && media_keys_->AreInUse())) {\n"
         "    if (!kept_timer_.IsActive()) {\n"
         "      kept_timer_.StartRepeating(base::Milliseconds(100), FROM_HERE);\n"
         "    }\n"
         "    return;\n"
         "  }\n"
         "  kept_timer_.Stop();\n"
         "  while (!kept_requests_.empty() && !is_closed_) {\n"
         "    async_event_queue_->EnqueueEvent(FROM_HERE,\n"
         "                                     *kept_requests_.TakeFirst());\n"
         "  }\n"
         "  kept_requests_.clear();\n"
         "}\n\n"
         "void MediaKeySession::OnSessionClosed("),
        ("  is_closed_ = true;\n  action_timer_.Stop();\n  pending_actions_.clear();\n",
         "  is_closed_ = true;\n  action_timer_.Stop();\n  pending_actions_.clear();\n"
         "  kept_timer_.Stop();       // Luzarix\n"
         "  kept_requests_.clear();   // Luzarix\n"),
        ("  visitor->Trace(action_timer_);\n",
         "  visitor->Trace(action_timer_);\n"
         "  visitor->Trace(kept_requests_);  // Luzarix\n"
         "  visitor->Trace(kept_timer_);     // Luzarix\n"),
    ],
    FOLDER + "media_keys.h": [
        ("  WebContentDecryptionModule* ContentDecryptionModule();\n",
         "  // Luzarix: whether they are set on an element with something to play.\n"
         "  bool AreInUse() const;\n\n"
         "  WebContentDecryptionModule* ContentDecryptionModule();\n"),
    ],
    FOLDER + "media_keys.cc": [
        ("bool MediaKeys::SessionTypeSupported(\n",
         "bool MediaKeys::AreInUse() const {  // Luzarix\n"
         "  return media_element_ && !reserved_for_media_element_ &&\n"
         "         media_element_->GetWebMediaPlayer();\n"
         "}\n\n"
         "bool MediaKeys::SessionTypeSupported(\n"),
    ],
}
