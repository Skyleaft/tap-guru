import 'package:material_3_expressive/material_3_expressive.dart';
import 'package:material_ui/material_ui.dart';

class TapGuruTheme {
  static const Color seedColor = Color(0xFF1B6B52);

  static M3EThemeData buildExpressiveTheme() {
    return M3EThemeData(
      colorScheme: M3EColorScheme.fromColorScheme(
        ColorScheme.fromSeed(
          seedColor: seedColor,
          brightness: Brightness.light,
        ),
      ),
    );
  }

  static ThemeData buildLightMaterialTheme() {
    return ThemeData(
      useMaterial3: true,
      colorScheme: ColorScheme.fromSeed(
        seedColor: seedColor,
        brightness: Brightness.light,
      ),
    );
  }

  static ThemeData buildDarkMaterialTheme() {
    return ThemeData(
      useMaterial3: true,
      colorScheme: ColorScheme.fromSeed(
        seedColor: seedColor,
        brightness: Brightness.dark,
      ),
    );
  }
}
