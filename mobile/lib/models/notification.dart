import 'json.dart';

/// `NotificationItem` — notifikasi sistem.
class NotificationItem {
  const NotificationItem({
    required this.id,
    required this.deviceId,
    required this.severity,
    required this.category,
    required this.title,
    required this.message,
    required this.isRead,
    required this.createdAt,
  });

  final String id;
  final String deviceId;

  /// info | warning | critical
  final String severity;
  final String category;
  final String title;
  final String message;
  final bool isRead;
  final DateTime? createdAt;

  factory NotificationItem.fromJson(Map<String, dynamic> j) => NotificationItem(
    id: str0(j['id']),
    deviceId: str0(j['device_id']),
    severity: str0(j['severity']),
    category: str0(j['category']),
    title: str0(j['title']),
    message: str0(j['message']),
    isRead: bool0(j['is_read']),
    createdAt: dt(j['created_at']),
  );
}

/// `NotificationsResponse` — GET /api/notifications.
class NotificationsResponse {
  const NotificationsResponse({required this.unreadCount, required this.items});

  final int unreadCount;
  final List<NotificationItem> items;

  factory NotificationsResponse.fromJson(Map<String, dynamic> j) =>
      NotificationsResponse(
        unreadCount: int0(j['unread_count']),
        items: mapList(j['items']).map(NotificationItem.fromJson).toList(),
      );
}

/// `ActivityLogItem` — GET /api/logs.
class ActivityLogItem {
  const ActivityLogItem({
    required this.id,
    required this.deviceId,
    required this.category,
    required this.status,
    required this.title,
    required this.details,
    required this.isSimulated,
    required this.createdAt,
  });

  final String id;
  final String deviceId;

  /// feeding | water_change | sensor_alert | device_status | system
  final String category;

  /// success | failed | warning | pending
  final String status;
  final String title;
  final String details;
  final bool isSimulated;
  final DateTime? createdAt;

  factory ActivityLogItem.fromJson(Map<String, dynamic> j) => ActivityLogItem(
    id: str0(j['id']),
    deviceId: str0(j['device_id']),
    category: str0(j['category']),
    status: str0(j['status']),
    title: str0(j['title']),
    details: str0(j['details']),
    isSimulated: bool0(j['is_simulated']),
    createdAt: dt(j['created_at']),
  );
}
