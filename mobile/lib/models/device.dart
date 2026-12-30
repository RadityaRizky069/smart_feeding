import 'enums.dart';
import 'json.dart';

/// `DeviceInfo` — perangkat IoT (juga datang via event WS device_status).
class DeviceInfo {
  const DeviceInfo({
    required this.id,
    required this.name,
    required this.deviceType,
    required this.mode,
    required this.connectionStatus,
    required this.mqttStatus,
    required this.lastSeen,
    required this.hasTurbiditySensor,
    required this.hasDoSensor,
    required this.hasLeakSensor,
    required this.hasFeederActuator,
    required this.hasDrainPump,
    required this.hasFillPump,
    required this.mqttVerified,
    this.firmwareVersion,
  });

  final String id;
  final String name;
  final String deviceType;
  final DeviceMode mode;
  final String connectionStatus;
  final String mqttStatus;
  final String? firmwareVersion;
  final DateTime? lastSeen;
  final bool hasTurbiditySensor;
  final bool hasDoSensor;
  final bool hasLeakSensor;
  final bool hasFeederActuator;
  final bool hasDrainPump;
  final bool hasFillPump;
  final bool mqttVerified;

  bool get isOnline => connectionStatus.toLowerCase() == 'online';

  factory DeviceInfo.fromJson(Map<String, dynamic> j) => DeviceInfo(
    id: str0(j['id']),
    name: str0(j['name']),
    deviceType: str0(j['device_type']),
    mode: DeviceMode.fromWire(str0(j['mode'])),
    connectionStatus: str0(j['connection_status']),
    mqttStatus: str0(j['mqtt_status']),
    firmwareVersion: strOrNull(j['firmware_version']),
    lastSeen: dt(j['last_seen']),
    hasTurbiditySensor: bool0(j['has_turbidity_sensor']),
    hasDoSensor: bool0(j['has_do_sensor']),
    hasLeakSensor: bool0(j['has_leak_sensor']),
    hasFeederActuator: bool0(j['has_feeder_actuator']),
    hasDrainPump: bool0(j['has_drain_pump']),
    hasFillPump: bool0(j['has_fill_pump']),
    mqttVerified: bool0(j['mqtt_verified']),
  );
}

class DevicesResponse {
  const DevicesResponse({
    required this.devices,
    required this.channelId,
    required this.pollIntervalSecs,
  });

  final List<DeviceInfo> devices;
  final int channelId;
  final int pollIntervalSecs;

  factory DevicesResponse.fromJson(Map<String, dynamic> j) => DevicesResponse(
    devices: mapList(j['devices']).map(DeviceInfo.fromJson).toList(),
    channelId: int0(j['channel_id']),
    pollIntervalSecs: int0(j['poll_interval_secs']),
  );
}
