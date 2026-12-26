"""The anchored edits of `30-network/push-messages.patch`: the client of Google's push service, which ungoogled-chromium
empties, is Chromium's own again (`components/gcm_driver`). It reaches the service only after a site was given
notifications and subscribed; before that nothing is stored and nothing is asked, as in Chrome. The service is told the
product, the system and the channel of Chrome (`gcm.product_category_for_subtypes` of a genuine profile)."""

PATCH = "luzarix/30-network/push-messages.patch"

EDITS = {
    "components/gcm_driver/gcm_client_impl.cc": [
        ('const char kSubtypeKey[] = "subtype";\n',
         'const char kSubtypeKey[] = "subtype";\n'
         'const char kSendMessageFromValue[] = "gcm@chrome.com";\n'),
        ('void GCMClientImpl::Start(StartMode start_mode) {\n',
         'void GCMClientImpl::Start(StartMode start_mode) {\n'
         '  DCHECK_NE(UNINITIALIZED, state_);\n'
         '  DCHECK(io_task_runner_->RunsTasksInCurrentSequence());\n'
         '\n'
         '  // The delay start behavior will be abandoned when Start has been called\n'
         '  // once with IMMEDIATE_START behavior.\n'
         '  if (start_mode == IMMEDIATE_START) {\n'
         '    start_mode_ = IMMEDIATE_START;\n'
         '  }\n'
         '\n'
         '  if (state_ == LOADED) {\n'
         '    // Start the GCM if not yet.\n'
         '    if (start_mode_ == IMMEDIATE_START) {\n'
         '      // Give up the scheduling to wipe out the store since now some one starts\n'
         '      // to use GCM.\n'
         '      destroying_gcm_store_ptr_factory_.InvalidateWeakPtrs();\n'
         '\n'
         '      StartGCM();\n'
         '    }\n'
         '    return;\n'
         '  }\n'
         '\n'
         '  // Bail out if the loading is not started or completed.\n'
         '  if (state_ != INITIALIZED) {\n'
         '    return;\n'
         '  }\n'
         '\n'
         '  // Once the loading is completed, the check-in will be initiated.\n'
         "  // If we're in lazy start mode, don't create a new store since none is really\n"
         '  // using GCM functionality yet.\n'
         '  gcm_store_->Load((start_mode_ == IMMEDIATE_START)\n'
         '                       ? GCMStore::CREATE_IF_MISSING\n'
         '                       : GCMStore::DO_NOT_CREATE,\n'
         '                   base::BindOnce(&GCMClientImpl::OnLoadCompleted,\n'
         '                                  weak_ptr_factory_.GetWeakPtr()));\n'
         '  state_ = LOADING;\n'),
        ("  if ((true)) return;\n", ""),
        ('  DCHECK(device_checkin_info_.IsValid());\n',
         '  DCHECK(device_checkin_info_.IsValid());\n'
         '  mcs_client_->Login(device_checkin_info_.android_id(),\n'
         '                     device_checkin_info_.secret());\n'),
        ('void GCMClientImpl::StartCheckin() {\n'
         '  DCHECK(io_task_runner_->RunsTasksInCurrentSequence());\n',
         'void GCMClientImpl::StartCheckin() {\n'
         '  DCHECK(io_task_runner_->RunsTasksInCurrentSequence());\n'
         '\n'
         '  // Make sure no checkin is in progress.\n'
         '  if (checkin_request_) {\n'
         '    return;\n'
         '  }\n'
         '\n'
         '  checkin_proto::ChromeBuildProto chrome_build_proto;\n'
         '  fcm::ToCheckinProtoVersion(chrome_build_info_, &chrome_build_proto);\n'
         '\n'
         '  CheckinRequest::RequestInfo request_info(\n'
         '      device_checkin_info_.android_id(), device_checkin_info_.secret(),\n'
         '      gservices_settings_.digest(), chrome_build_proto);\n'
         '  checkin_request_ = std::make_unique<CheckinRequest>(\n'
         '      gservices_settings_.GetCheckinURL(), request_info,\n'
         '      fcm::GetBackoffPolicy(),\n'
         '      base::BindOnce(&GCMClientImpl::OnCheckinCompleted,\n'
         '                     weak_ptr_factory_.GetWeakPtr()),\n'
         '      url_loader_factory_, io_task_runner_, &recorder_);\n'
         '  checkin_request_->Start();\n'),
        ('void GCMClientImpl::SchedulePeriodicCheckin() {\n'
         '  DCHECK(io_task_runner_->RunsTasksInCurrentSequence());\n',
         'void GCMClientImpl::SchedulePeriodicCheckin() {\n'
         '  DCHECK(io_task_runner_->RunsTasksInCurrentSequence());\n'
         '\n'
         '  // Make sure no checkin is in progress.\n'
         '  if (checkin_request_.get()) {\n'
         '    return;\n'
         '  }\n'
         '\n'
         '  // There should be only one periodic checkin pending at a time. Removing\n'
         '  // pending periodic checkin to schedule a new one.\n'
         '  periodic_checkin_ptr_factory_.InvalidateWeakPtrs();\n'
         '\n'
         '  base::TimeDelta time_to_next_checkin = GetTimeToNextCheckin();\n'
         '  if (time_to_next_checkin.is_negative()) {\n'
         '    time_to_next_checkin = base::TimeDelta();\n'
         '  }\n'
         '\n'
         '  io_task_runner_->PostDelayedTask(\n'
         '      FROM_HERE,\n'
         '      base::BindOnce(&GCMClientImpl::StartCheckin,\n'
         '                     periodic_checkin_ptr_factory_.GetWeakPtr()),\n'
         '      time_to_next_checkin);\n'),
        ('  DCHECK_EQ(state_, READY);\n'
         '  DCHECK(io_task_runner_->RunsTasksInCurrentSequence());\n'
         '}\n',
         '  DCHECK_EQ(state_, READY);\n'
         '  DCHECK(io_task_runner_->RunsTasksInCurrentSequence());\n'
         '\n'
         '  mcs_proto::DataMessageStanza stanza;\n'
         '  stanza.set_ttl(message.time_to_live);\n'
         '  stanza.set_sent(clock_->Now().ToInternalValue() /\n'
         '                  base::Time::kMicrosecondsPerSecond);\n'
         '  stanza.set_id(message.id);\n'
         '  stanza.set_from(kSendMessageFromValue);\n'
         '  stanza.set_to(receiver_id);\n'
         '  stanza.set_category(app_id);\n'
         '\n'
         '  for (auto iter = message.data.begin(); iter != message.data.end(); ++iter) {\n'
         '    mcs_proto::AppData* app_data = stanza.add_app_data();\n'
         '    app_data->set_key(iter->first);\n'
         '    app_data->set_value(iter->second);\n'
         '  }\n'
         '\n'
         '  MCSMessage mcs_message(stanza);\n'
         '  DVLOG(1) << "MCS message size: " << mcs_message.size();\n'
         '  mcs_client_->SendMessage(mcs_message);\n'
         '}\n'),
    ],
    "components/gcm_driver/gcm_driver_desktop.cc": [
        ('  return GCMClient::GCM_DISABLED;\n',
         '  if (gcm_started_) {\n'
         '    return GCMClient::SUCCESS;\n'
         '  }\n'
         '\n'
         '  // Have any app requested the service?\n'
         '  if (app_handlers().empty()) {\n'
         '    return GCMClient::UNKNOWN_ERROR;\n'
         '  }\n'
         '\n'
         '  if (!delayed_task_controller_) {\n'
         '    delayed_task_controller_ = std::make_unique<GCMDelayedTaskController>();\n'
         '  }\n'
         '\n'
         '  // Note that we need to pass weak pointer again since the existing weak\n'
         '  // pointer in IOWorker might have been invalidated when GCM is stopped.\n'
         '  io_thread_->PostTask(\n'
         '      FROM_HERE, base::BindOnce(&GCMDriverDesktop::IOWorker::Start,\n'
         '                                base::Unretained(io_worker_.get()), start_mode,\n'
         '                                weak_ptr_factory_.GetWeakPtr(),\n'
         '                                /*time_task_posted=*/base::TimeTicks::Now()));\n'
         '\n'
         '  return GCMClient::SUCCESS;\n'),
    ],
    "chrome/browser/gcm/gcm_profile_service_factory.cc": [
        ("      content::GetNetworkConnectionTracker(), chrome::GetChannel(),\n"
         "      gcm::GetProductCategoryForSubtypes(profile->GetPrefs()),\n",
         "      // Luzarix: the product of the browser the profile shows to sites.\n"
         "      content::GetNetworkConnectionTracker(), version_info::Channel::STABLE,\n"
         "      \"com.chrome.windows\",\n"),
    ],
}
