# Laravel Rust boilerplate for Wodby

A [Laravel Rust](https://laravel.com/rust/docs) application with an Inertia, React and TypeScript frontend, ready
to deploy on Kubernetes with [Wodby](https://wodby.com). It is Laravel's own
[`laravel/rust`](https://github.com/laravel/rust) application skeleton, as Laravel publishes it for the released
framework in [`laravel/cloud-starter-laravel-rust`](https://github.com/laravel/cloud-starter-laravel-rust), with the
few additions Wodby needs.

Deploy it with the [Laravel Rust stack](https://wodby.com/stacks/laravel-rust), which runs it on the
[Laravel Rust service](https://github.com/wodby/service-laravel-rust) with PostgreSQL.

## What Wodby adds to the skeleton

- **Hosts and proxies** (`src/wodby.rs`, called from `src/app.rs`). Wodby's ingress terminates HTTPS in front of the application, and an
  environment answers on several hosts: its routes, custom domains and its name inside the environment. When the
  application runs on Wodby, it trusts the private networks the ingress connects from, so generated URLs start with
  `https://`, and it accepts the hosts Wodby lists in `WODBY_HOSTS`. Elsewhere, Laravel's defaults apply.
  `TRUSTED_PROXIES`, a comma-separated list of addresses or networks, replaces the trusted networks.
- **`.wodby/pipeline.yml`**: Wodby CI checks the code with `cargo fmt --check` and builds the image with the service's
  Dockerfile: `npm ci && npm run build`, then `cargo build --release --locked`. The image holds the binary and `public/`, `resources/views/` and `storage/`.
- **`.wodby/post-deployment.yml`**: after a deployment, checks that `/up` and the welcome page answer.

The service sets the rest through environment variables: the application key, `APP_URL`, the database and Redis
URLs, the listening address and port, and the session, cache and queue stores. Don't commit a `.env` file.

## Deployments

- Migrations run before each new version rolls out (`migrate --force`), while the previous version keeps serving.
  Keep them compatible with the previous version.
- The stack's queue worker runs `queue:work` and its scheduler runs `schedule:work`.
- Tests use PostgreSQL (`RefreshDatabase`), so Wodby CI doesn't run them. Run `cargo test` where a database is
  available.

## Develop locally

Follow Laravel's [installation guide](https://laravel.com/rust/docs/installation): copy `.env.example` to `.env`,
run `key:generate` and `migrate`, then `npm run dev` (nodemon rebuilds the app on changes).

## License

The Laravel Rust skeleton is open-sourced software licensed under the [MIT license](LICENSE.md).
