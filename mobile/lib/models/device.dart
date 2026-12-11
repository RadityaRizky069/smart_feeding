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

/// `MqttPublicConfig` — ringkasan koneksi broker (informasi, bukan kredensial).
class MqttPublicConfig {
  const MqttPublicConfig({
    required this.brokerHost,
    required this.brokerPort,
    required this.clientId,
    required this.topicPrefix,
    required this.credentialsConfigured,
    required this.verified,
    required this.status,
    required this.notice,
  });

  final String brokerHost;
  final int brokerPort;
  final String clientId;
  final String topicPrefix;
  final bool credentialsConfigured;
  final bool verified;
  final String status;
  final String notice;

  factory MqttPublicConfig.fromJson(Map<String, dynamic> j) => MqttPublicConfig(
    brokerHost: str0(j['broker_host']),
    brokerPort: int0(j['broker_port']),
    clientId: str0(j['client_id']),
    topicPrefix: str0(j['topic_prefix']),
    credentialsConfigured: bool0(j['credentials_configured']),
    verified: bool0(j['verified']),
    status: str0(j['status']),
    notice: str0(j['notice']),
  );
}

/// `DevicesResponse` — GET /api/devices.
class DevicesResponse {
  const DevicesResponse({required this.devices, required this.mqtt});

  final List<DeviceInfo> devices;
  final MqttPublicConfig mqtt;

  factory DevicesResponse.fromJson(Map<String, dynamic> j) => DevicesResponse(
    devices: mapList(j['devices']).map(DeviceInfo.fromJson).toList(),
    mqtt: MqttPublicConfig.fromJson(
      (j['mqtt'] as Map?)?.cast<String, dynamic>() ?? const {},
    ),
  );
}

/// `MqttTestResponse` — POST /api/devices/mqtt/test.
class MqttTestResponse {
  const MqttTestResponse({
    required this.connected,
    required this.verified,
    required this.message,
  });

  final bool connected;
  final bool verified;
  final String message;

  factory MqttTestResponse.fromJson(Map<String, dynamic> j) => MqttTestResponse(
    connected: bool0(j['connected']),
    verified: bool0(j['verified']),
    message: str0(j['message']),
  );
}
