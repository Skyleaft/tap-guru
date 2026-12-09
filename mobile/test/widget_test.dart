import 'package:flutter_test/flutter_test.dart';
import 'package:tapguru_mobile/features/updater/updater_service.dart';

void main() {
  test('UpdaterService compares semver tags accurately', () {
    expect(UpdaterService.compareSemver('v1.2.0', '1.0.0'), greaterThan(0));
    expect(UpdaterService.compareSemver('1.0.0', 'v1.0.0'), 0);
    expect(UpdaterService.compareSemver('1.0.1', '1.1.0'), lessThan(0));
  });

  test('UpdaterService restricts APK downloads to official GitHub HTTPS URLs', () {
    expect(
      UpdaterService.isAllowedGithubDownloadUrl(
        'https://github.com/tapguru/tapguru-mobile/releases/download/v1.0.1/app.apk',
      ),
      isTrue,
    );
    expect(
      UpdaterService.isAllowedGithubDownloadUrl(
        'https://objects.githubusercontent.com/github-production-release-asset/app.apk',
      ),
      isTrue,
    );
    expect(
      UpdaterService.isAllowedGithubDownloadUrl('http://github.com/app.apk'),
      isFalse,
    );
    expect(
      UpdaterService.isAllowedGithubDownloadUrl('https://evil.example.com/app.apk'),
      isFalse,
    );
  });
}
