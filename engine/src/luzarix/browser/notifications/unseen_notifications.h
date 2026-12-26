// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_NOTIFICATIONS_UNSEEN_NOTIFICATIONS_H_
#define LUZARIX_BROWSER_NOTIFICATIONS_UNSEEN_NOTIFICATIONS_H_

#include <map>
#include <memory>
#include <string>

#include "base/memory/raw_ptr.h"
#include "chrome/browser/notifications/notification_platform_bridge.h"
#include "url/gurl.h"

namespace luzarix::notifications {

// The Action Center of an offscreen host: it keeps the notifications of the
// sites, as Windows does with those nobody touches, and shows none. A site sees
// that its notification is there until it closes it itself.
class UnseenNotifications : public NotificationPlatformBridge {
 public:
  UnseenNotifications();
  ~UnseenNotifications() override;

  // NotificationPlatformBridge:
  void Display(NotificationHandler::Type type,
               Profile* profile,
               const message_center::Notification& notification,
               std::unique_ptr<NotificationCommon::Metadata> metadata) override;
  void Close(Profile* profile, const std::string& notification_id) override;
  void GetDisplayed(Profile* profile,
                    GetDisplayedNotificationsCallback callback) const override;
  void GetDisplayedForOrigin(
      Profile* profile,
      const GURL& origin,
      GetDisplayedNotificationsCallback callback) const override;
  void SetReadyCallback(NotificationBridgeReadyCallback callback) override;
  void DisplayServiceShutDown(Profile* profile) override;

 private:
  // The sites of a profile's notifications by the notification's id.
  using Kept = std::map<std::string, GURL>;

  std::map<raw_ptr<Profile>, Kept> kept_;
};

}  // namespace luzarix::notifications

#endif  // LUZARIX_BROWSER_NOTIFICATIONS_UNSEEN_NOTIFICATIONS_H_
