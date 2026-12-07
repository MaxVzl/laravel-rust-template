<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## What's included

This application ships with the equivalent of Laravel's React starter kit, built on Inertia, React and Tailwind:

- Registration, login, logout and password reset.
- Email verification.
- Password confirmation for sensitive pages.
- Two-factor authentication (TOTP, recovery codes).
- Passkeys (WebAuthn): sign in without a password, confirm your password with a passkey. `APP_URL` (scheme, host and port) must match the URL you open in the browser, otherwise WebAuthn ceremonies fail. Single-use ceremonies also need a server-side session driver (database or redis), not the cookie driver.
- A dashboard behind authentication.
- Profile, security (password, two-factor authentication, passkeys) and appearance settings, including account deletion.

Inertia history encryption needs HTTPS or localhost, because it relies on the browser's Web Crypto API.

After running `laravel migrate` and `laravel db:seed`, you can sign in with the seeded test account:

- Email: `test@example.com`
- Password: `password`

## Deployment

The `Dockerfile` builds a production image: the release binary, the Vite assets, and the views, served on port `8000` with a health check on `/up`. The `Docker` workflow pushes it to `ghcr.io/<owner>/<repo>`:

- every push to `main` publishes `main` and `sha-<commit>`;
- every release cut by release-please publishes `X.Y.Z`, `X.Y` and `latest`.

To run it on [Coolify](https://coolify.io):

1. Create a PostgreSQL database.
2. Create an application from the Docker image `ghcr.io/<owner>/<repo>:latest`, on port `8000`, with your domain. If the package is private, add a GHCR login to the server first.
3. Set its environment: `APP_KEY` (from `laravel key:generate --show`), `APP_URL` (your exact HTTPS URL, which passkeys and trusted hosts depend on), `DATABASE_URL` (the database's internal URL), and a real mailer such as `MAIL_MAILER=resend` with `RESEND_API_KEY`, since verification and password reset emails go nowhere with `log`. Sessions, cache and queue default to the database.
4. Set the post-deployment command to `./laravel-rust-template migrate --force`.
5. To redeploy on every release, copy the application's deploy webhook and an API token into the `COOLIFY_WEBHOOK` and `COOLIFY_TOKEN` repository secrets.

The app trusts `X-Forwarded-*` headers from Docker networks (`trust_proxies` in `src/app.rs`), where Coolify's proxy runs. Once you add queued jobs or scheduled tasks, run `queue:work` as a second application on the same image, and `schedule:run` as a Coolify scheduled task every minute.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
