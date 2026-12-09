class AppConfig {
  static const String apiBaseUrl = String.fromEnvironment(
    'TAVGURU_API_URL',
    defaultValue: 'http://10.0.2.2:8080/api/v1',
  );

  static const String googleServerClientId = String.fromEnvironment(
    'GOOGLE_SERVER_CLIENT_ID',
    defaultValue: '',
  );

  static const String defaultGithubRepo = String.fromEnvironment(
    'GITHUB_RELEASES_REPO',
    defaultValue: 'tapguru/tapguru-mobile',
  );
}
