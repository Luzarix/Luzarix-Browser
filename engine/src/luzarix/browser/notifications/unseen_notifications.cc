// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/notifications/unseen_notifications.h"

#include <set>
#include <utility>

#include "base/functional/bind.h"
#include "base/functional/callback.h"
#include "base/location.h"
#include "base/task/sequenced_task_runner.h"
#include "ui/message_center/public/cpp/notification.h"
#include "url/origin.h"

namespace luzarix::notifications {

namespace {

void Answer(GetDisplayedNotificationsCallback callback,
            std::set<std::string> ids) {
  base::SequencedTaskRunner::GetCurrentDefault()->PostTask(
      FROM_HERE, base::BindOnce(std::move(callback), std::move(ids),
                                /*supports_synchronization=*/true));
}

}  // namespace

UnseenNotifications::UnseenNotifications() = default;

UnseenNotifications::~UnseenNotifications() = default;

void UnseenNotifications::Display(
    NotificationHandler::Type type,
    Profile* profile,
    const message_center::Notification& notification,
    std::unique_ptr<NotificationCommon::Metadata> metadata) {
  kept_[profile][notification.id()] = notification.origin_url();
}

void UnseenNotifications::Close(Profile* profile,
                                const std::string& notification_id) {
  if (const auto of_profile = kept_.find(profile); of_profile != kept_.end()) {
    of_profile->second.erase(notification_id);
  }
}

void UnseenNotifications::GetDisplayed(
    Profile* profile,
    GetDisplayedNotificationsCallback callback) const {
  GetDisplayedForOrigin(profile, GURL(), std::move(callback));
}

void UnseenNotifications::GetDisplayedForOrigin(
    Profile* profile,
    const GURL& origin,
    GetDisplayedNotificationsCallback callback) const {
  std::set<std::string> ids;
  if (const auto of_profile = kept_.find(profile); of_profile != kept_.end()) {
    for (const auto& [id, site] : of_profile->second) {
      if (origin.is_empty() || url::IsSameOriginWith(site, origin)) {
        ids.insert(id);
      }
    }
  }
  Answer(std::move(callback), std::move(ids));
}

void UnseenNotifications::SetReadyCallback(
    NotificationBridgeReadyCallback callback) {
  std::move(callback).Run(/*success=*/true);
}

void UnseenNotifications::DisplayServiceShutDown(Profile* profile) {
  if (profile) {
    kept_.erase(profile);
  } else {
    kept_.clear();
  }
}

}  // namespace luzarix::notifications
