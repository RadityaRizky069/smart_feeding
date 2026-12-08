import 'json.dart';

/// `SystemSettings` — GET/PUT /api/settings.
class SystemSettings {
  const SystemSettings({
    required this.aquariumName,
    required this.aquariumDescription,
    required this.fishCount,
    required this.tempMin,
    required this.tempMax,
    required this.phMin,
    required this.phMax,
    required this.waterLevelMin,
    required this.waterLevelMax,
    required this.maxFeedingsPerDay,
    required this.defaultFeedingPortion,
    required this.defaultFeedingGrams,
    required this.autoFeedingEnabled,
    required this.autoWaterChangeEnabled,
    required this.waterTargetLevel,
    required this.waterChangePercent,
    required this.updatedAt,
  });

  final String aquariumName;
  final String aquariumDescription;
  final int fishCount;
  final double tempMin;
  final double tempMax;
  final double phMin;
  final double phMax;
  final double waterLevelMin;
  final double waterLevelMax;
  final int maxFeedingsPerDay;
  final String defaultFeedingPortion;
  final double defaultFeedingGrams;
  final bool autoFeedingEnabled;
  final bool autoWaterChangeEnabled;
  final double waterTargetLevel;
  final double waterChangePercent;
  final DateTime? updatedAt;

  factory SystemSettings.fromJson(Map<String, dynamic> j) => SystemSettings(
    aquariumName: str0(j['aquarium_name']),
    aquariumDescription: str0(j['aquarium_description']),
    fishCount: int0(j['fish_count']),
    tempMin: dbl0(j['temp_min']),
    tempMax: dbl0(j['temp_max']),
    phMin: dbl0(j['ph_min']),
    phMax: dbl0(j['ph_max']),
    waterLevelMin: dbl0(j['water_level_min']),
    waterLevelMax: dbl0(j['water_level_max']),
    maxFeedingsPerDay: int0(j['max_feedings_per_day']),
    defaultFeedingPortion: str0(j['default_feeding_portion']),
    defaultFeedingGrams: dbl0(j['default_feeding_grams']),
    autoFeedingEnabled: bool0(j['auto_feeding_enabled']),
    autoWaterChangeEnabled: bool0(j['auto_water_change_enabled']),
    waterTargetLevel: dbl0(j['water_target_level']),
    waterChangePercent: dbl0(j['water_change_percent']),
    updatedAt: dt(j['updated_at']),
  );
}
