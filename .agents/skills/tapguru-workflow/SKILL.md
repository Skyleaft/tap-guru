---
name: tapguru-workflow
description: >-
  Project workflow and conventions for TapGuru (Rust Axum backend + Flutter
  mobile app). Use this skill when implementing features, fixing bugs,
  modifying authentication/SSO, updating mobile UI, or verifying builds across
  backend/ and mobile/.
---

# TapGuru Project Workflow

Guide for working across the TapGuru monorepo (`backend/` in Rust and `mobile/`
in Flutter). For full architecture context, refer to
`technical_design_document_tapguru.md`.

## Repository Layout

- `backend/` — Rust (`tapguru-backend`) using `axum` 0.8, `sea-orm` 2.0, `tokio`,
  and PostgreSQL (`migration/` workspace member).
- `mobile/` — Flutter (`tapguru_mobile`) using `flutter_riverpod`,
  `material_3_expressive`, `material_ui`, and `google_sign_in`.
- `frontend/` — Web admin/operator dashboard.

## Backend Conventions (`backend/`)

1. **Feature-Sliced Structure**:
   - Auth handlers live in `backend/src/features/auth/` (`google_sso.rs`,
     `jwks.rs`, `local_auth.rs`, `dto.rs`).
   - Configuration is loaded in `backend/src/config.rs` (`AppConfig::from_env`).
2. **Google SSO & Domain Guard**:
   - `verify_google_id_token` in `backend/src/features/auth/jwks.rs` verifies
     Google JWKS RSA signature, `aud`, `iss`, `exp`, and `email_verified`.
   - Domain restriction is enforced in `backend/src/features/auth/google_sso.rs`
     **only for self-registration** when a user is not yet in `users`:
     - Existing users in `users` (matched by `google_sub` or `email`, including
       `@gmail.com`) are allowed to sign in if `is_active == true`.
     - New users may auto-create an account only if their email domain matches
       `belajar.id` (including subdomains like `*.belajar.id`) or
       `GOOGLE_ALLOWED_DOMAIN` (plus `GOOGLE_ALLOWED_HD` when configured).
     - Unregistered users from other domains are rejected with `403 Forbidden`
       (`ACCOUNT_NOT_REGISTERED`).

## Mobile Conventions (`mobile/`)

1. **Authentication (`mobile/lib/features/auth/`)**:
   - Do **not** lock `GoogleSignIn.instance.initialize` with `hostedDomain` or
     reject non-`belajar.id` domains on the client; let the backend enforce
     account/domain rules.
   - On sign-in failure in `auth_provider.dart`, call
     `GoogleSignIn.instance.signOut()` in `catch` so the user can pick another
     account on retry.
   - For logout in `mobile/lib/main.dart`, show a non-dismissible
     `AlertDialog` spinner (`PopScope(canPop: false)`) on the root navigator and
     close it in `finally` via `navigator.pop()`, because `TapGuruApp` swaps
     `home:` when `auth.user` becomes `null`.
2. **UI & Theme (`mobile/lib/core/theme/app_theme.dart`)**:
   - Use `Theme.of(context).colorScheme` and `Theme.of(context).textTheme` so
     screens adapt to both light and dark Material 3 Expressive themes.
   - `TapGuruHomeShell` uses `Scaffold(extendBody: true)` with
     `_FloatingGlassNavBar` (`ClipRRect` + `BackdropFilter` blur).

## Verification Steps

1. **Backend**:
   - Run `cargo check --manifest-path backend/Cargo.toml` and
     `cargo check --tests --manifest-path backend/Cargo.toml` to verify library
     and unit test compilation.
   - Run `cargo test --manifest-path backend/Cargo.toml` when MSVC `link.exe`
     is available in the active shell environment.
2. **Mobile**:
   - Run `flutter analyze` or use the `dart-mcp-server` `analyze_files` tool on
     `mobile/` (after registering the `mobile/` root) to confirm zero analyzer
     errors.
