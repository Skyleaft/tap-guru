import 'dart:math' as math;

import 'package:flutter/widgets.dart';

/// Shared responsive layout helpers for mobile, compact phones, landscape,
/// and tablet viewports.
class ResponsiveLayout {
  const ResponsiveLayout._();

  static const double compactWidth = 360;
  static const double wideWidth = 600;
  static const double defaultMaxContentWidth = 680;
  static const double navBarMaxWidth = 520;

  static bool isCompact(BuildContext context) =>
      MediaQuery.sizeOf(context).width < compactWidth;

  static bool isWide(BuildContext context) =>
      MediaQuery.sizeOf(context).width >= wideWidth;

  /// Horizontal padding that tightens slightly on compact phones and centers
  /// content up to [maxWidth] on tablets/landscape without restricting scroll
  /// hit-testing.
  static double horizontalPadding(
    BuildContext context, {
    double maxWidth = defaultMaxContentWidth,
    double compactHorizontal = 12,
    double regularHorizontal = 16,
  }) {
    final width = MediaQuery.sizeOf(context).width;
    final base = width < compactWidth ? compactHorizontal : regularHorizontal;
    if (width <= maxWidth + base * 2) return base;
    return math.max(base, (width - maxWidth) / 2);
  }

  /// Padding for scrollable screens inside [Scaffold] (including those with
  /// `extendBody: true` and floating bottom navigation bars).
  static EdgeInsets listPadding(
    BuildContext context, {
    double top = 16,
    double bottomExtra = 24,
    double maxWidth = defaultMaxContentWidth,
  }) {
    final horizontal = horizontalPadding(context, maxWidth: maxWidth);
    final bottom = MediaQuery.paddingOf(context).bottom + bottomExtra;
    return EdgeInsets.fromLTRB(horizontal, top, horizontal, bottom);
  }
}
