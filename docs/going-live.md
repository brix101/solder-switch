# Going live

This is the step-by-step plan for putting Solder & Switch on a public URL and taking real payments (Stage 6 in `ROADMAP.md`). Work through it in order: each part relies on the parts before it. Tick the boxes here as you go, then tick the matching items in the roadmap.

**Done when:** the shop runs on your domain over HTTPS, a real small purchase goes through end to end (payment, confirmation email, order in the admin), and you have refunded it.

Contents:

1. [Before you start](#1-before-you-start)
2. [Pick a host](#2-pick-a-host)
3. [Database](#3-database)
4. [Photo storage](#4-photo-storage)
5. [Build and deploy](#5-build-and-deploy)
6. [Production settings](#6-production-settings)
7. [Domain and HTTPS](#7-domain-and-https)
8. [Email](#8-email)
9. [Google sign-in](#9-google-sign-in)
10. [Stripe live mode](#10-stripe-live-mode)
11. [Queue worker and scheduler](#11-queue-worker-and-scheduler)
12. [Your admin account](#12-your-admin-account)
13. [Shop pages](#13-shop-pages)
14. [Privacy and logs](#14-privacy-and-logs)
15. [Launch-day check](#15-launch-day-check)
16. [After launch](#16-after-launch)

The full list of settings is in the [appendix](#appendix-production-environment).

---

## 1. Before you start

- [ ] All tests pass: `cargo test`.
- [ ] `cargo clippy --all-targets`, `npm run types:check` and `npm run check` are clean.
- [ ] Production builds work on your machine: `cargo build --release` and `npm run build`.
- [ ] Try the release build against your Docker Postgres:
  ```shell
  ./target/release/solder-switch migrate
  ./target/release/solder-switch
  ```
  Compare its size and start-up time with the debug build. (This is one of the roadmap's "Try it yourself" items.)
- [ ] Decide on the shop's name, domain and the email address customers will see (such as `orders@yourdomain.com`).

## 2. Pick a host

The app compiles to one binary with the migrations built in. The binary needs `public/` (the built assets), `resources/views/` and a writable `storage/` next to it. Uploaded photos must **not** live in `storage/` in production, because most hosts erase it on every deploy (see [Photo storage](#4-photo-storage)).

| | Laravel Cloud (recommended) | Railway, Fly.io or a VPS with Docker |
| --- | --- | --- |
| Build | Cloud runs `cargo build --release` and `npm run build` | You write a Dockerfile ([below](#option-b-docker-railway-flyio-a-vps)) |
| `APP_KEY` | Created for each environment | You generate it |
| Trusted proxy | Automatic | You add `trust_proxies` |
| Postgres | Managed, one click | The host's add-on, or Neon/Supabase |
| Queue worker | Managed queues (`QUEUE_CONNECTION=cloud`, the `sqs` feature is already on) | A second process running `queue:work` |
| Scheduler | A toggle | A cron entry or the host's cron service |
| Photo storage | Cloud Object Storage, or R2 | R2 or S3 |

- [ ] **Choose:** Laravel Cloud has the least to set up and to get wrong, so start there unless the price or region doesn't suit you.

## 3. Database

- [ ] Create a managed **Postgres 17** database, the same version as `compose.yaml`, in the same region as the app.
- [ ] Turn on daily backups (and point-in-time recovery if the plan has it).
- [ ] Copy its connection URL into production's `DATABASE_URL`. Keep `DB_CONNECTION=postgres`.
- [ ] Don't copy your local data. Production starts empty: migrations create the tables, and you add the real products in the admin.
- [ ] **Never run `db:seed` in production.** The default seeder creates `test@example.com` as an **admin**, with the factory's password.

## 4. Photo storage

Product photos are saved to the disk named by `PRODUCT_PHOTOS_DISK`, which is `public` (local files) in development.

- [ ] Add the `s3` feature to `laravel-rust` in `Cargo.toml`, next to `database-postgres`, `redis`, `search` and `sqs`. Then run `cargo build` and commit.
- [ ] Create a bucket. Cloudflare R2 is a good fit: there's no fee for downloads, which is most of a shop's traffic.
  - [ ] Allow public reads: on R2, connect a custom domain such as `images.yourdomain.com`, or turn on the `r2.dev` URL.
  - [ ] Create an API token that can read and write **this bucket only**.
- [ ] Set these in production:
  ```ini
  PRODUCT_PHOTOS_DISK=s3
  AWS_ACCESS_KEY_ID=…
  AWS_SECRET_ACCESS_KEY=…
  AWS_DEFAULT_REGION=auto                                   # "auto" for R2, the real region for S3
  AWS_BUCKET=solder-switch-photos
  AWS_ENDPOINT=https://<account-id>.r2.cloudflarestorage.com # R2 only
  AWS_URL=https://images.yourdomain.com                     # the bucket's public address
  ```
- [ ] After the first deploy, upload one photo in the admin and check that its URL starts with `AWS_URL` and that it loads in a private window.

## 5. Build and deploy

Whichever host you choose, every deploy does the same four things:

1. Build the binary (`cargo build --release`) and the assets (`npm ci && npm run build`).
2. Run `solder-switch migrate --force` **once**, before the new version takes traffic. In production `migrate` asks for confirmation, so `--force` is needed.
3. Start the new server, and stop the old one with `SIGTERM`. In-flight requests get `SERVER_SHUTDOWN_TIMEOUT` seconds (default 20) to finish.
4. Restart the queue worker so it runs the new code.

### Option A: Laravel Cloud

- [ ] Connect the Git repository and create a production environment.
- [ ] Build commands:
  ```shell
  cargo build --release
  npm ci && npm run build
  ```
- [ ] Deploy commands:
  ```shell
  solder-switch migrate --force
  ```
- [ ] Attach a Postgres database and (if you use it) Object Storage. Add the remaining settings from the [appendix](#appendix-production-environment).
- [ ] Turn on the **Scheduler** toggle and the queue (see [section 11](#11-queue-worker-and-scheduler)).

### Option B: Docker (Railway, Fly.io, a VPS)

- [ ] Add a `Dockerfile` with three stages: Rust builds the binary, Node builds the assets, and a small final image holds only what runs. A starting point (check the Rust and Node versions against your machine):
  ```dockerfile
  FROM rust:1-bookworm AS rust
  WORKDIR /app
  COPY . .
  RUN cargo build --release

  FROM node:22-bookworm AS assets
  WORKDIR /app
  COPY package.json package-lock.json ./
  RUN npm ci
  COPY . .
  RUN npm run build

  FROM debian:bookworm-slim
  RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
      && rm -rf /var/lib/apt/lists/*
  WORKDIR /app
  COPY --from=rust /app/target/release/solder-switch ./solder-switch
  COPY --from=assets /app/public ./public
  COPY resources/views ./resources/views
  RUN mkdir -p storage && useradd --system app && chown app storage
  USER app
  ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8000
  EXPOSE 8000
  CMD ["./solder-switch"]
  ```
- [ ] Add a `.dockerignore` with `target`, `node_modules`, `.env` and `storage`, so secrets and build output never enter the image.
- [ ] Build and run it locally against your Docker Postgres before deploying anywhere (a roadmap "Try it yourself" item).
- [ ] On the host, run the same image three ways:
  - **web:** `./solder-switch`
  - **worker:** `./solder-switch queue:work`
  - **release / pre-deploy command:** `./solder-switch migrate --force`
- [ ] Point the host's health check at `/up`. It returns 200 once the app has started.

## 6. Production settings

- [ ] `APP_ENV=production` and `APP_DEBUG=false`. With debug on, error pages show the code, the route and the request to anyone.
- [ ] A **new** `APP_KEY`, never your local one. Generate it with `./solder-switch key:generate --show`. (Laravel Cloud does this for you.) Changing it later logs everyone out, so set it once.
- [ ] `APP_URL=https://yourdomain.com`. It must be the real address: it is used in email links, password-reset and verification links, and the Stripe and Google callback URLs. In production, requests for any other host get a 400.
- [ ] `APP_NAME="Solder & Switch"`. It's the sender name on emails (`MAIL_FROM_NAME` uses it).
- [ ] **Trusted proxy** (not on Laravel Cloud). Without it, links come out as `http://` and every visitor seems to have the load balancer's IP address, which breaks the login and verification rate limits. Add it in `src/app.rs`:
  ```rust
  .with_middleware(|middleware, _| {
      middleware.trust_proxies(["10.0.0.0/8"]); // the host's load balancer network
      // …the existing web middleware
  })
  ```
  Ask your host for its proxy's address range. Use `"*"` only if the host replaces any `X-Forwarded-For` header the visitor sent.
- [ ] `LOG_LEVEL=info` (or `warn`) and `LOG_CHANNEL=stderr`, so the host collects the logs.
- [ ] Keep `SESSION_DRIVER=database`, `CACHE_STORE=database` and `SEARCH_ENGINE=database` (the default). Full-text search needs nothing more.
- [ ] Set `LOW_STOCK_THRESHOLD` if 3 isn't right for you.

## 7. Domain and HTTPS

- [ ] Check that the name is free, and that no trademark or shop already uses it. Then buy the domain.
- [ ] Add the host's DNS records (usually a CNAME for `www` and an A/ALIAS record for the bare domain). The host issues the HTTPS certificate.
- [ ] Choose one address, with or without `www`, redirect the other to it, and use the chosen one in `APP_URL`.
- [ ] Check that `http://` redirects to `https://`.

## 8. Email

The shop sends sign-up verification, password resets, order confirmations and the low-stock alert. In development `MAIL_MAILER=log` just writes them to the log.

- [ ] Create an account with a sending provider. Resend is already set up in `.env.example`.
- [ ] Verify the sending domain: add the provider's **SPF** and **DKIM** DNS records, and a **DMARC** record (`v=DMARC1; p=none; rua=mailto:you@…` to start). Without these, emails land in spam.
- [ ] Set:
  ```ini
  MAIL_MAILER=resend
  RESEND_API_KEY=re_…
  MAIL_FROM_ADDRESS=orders@yourdomain.com
  ```
- [ ] Emails are queued, so the queue worker must be running ([section 11](#11-queue-worker-and-scheduler)).
- [ ] Test: sign up with a real address, and check the verification email arrives in the inbox (not spam) and its link uses your domain.

## 9. Google sign-in

- [ ] Google Cloud console → APIs & Services → Credentials → your OAuth client: add the production **Authorized redirect URI**: `https://yourdomain.com/auth/google/callback`. Keep the localhost one for development, or create a separate client for production (cleaner).
- [ ] OAuth consent screen: set the app name, the support email, your logo, the home page and the **privacy policy URL** ([section 13](#13-shop-pages)), and add your domain under Authorized domains.
- [ ] **Publish the app** (move it from *Testing* to *In production*). In Testing, only listed test users can sign in. The shop asks only for name and email (basic scopes), so Google won't need a full review, though it may verify the branding.
- [ ] Put the production `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET` in production's settings.
- [ ] Test: sign in with a Google account that isn't a test user.

## 10. Stripe live mode

Do this last: once it's on, the money is real.

- [ ] Do a full test-mode run on the deployed site first. Buy as a guest and as a logged-in customer, with a discount code; cancel at Stripe (the stock comes back after the session expires); and check that the confirmation email and the admin order are right.
- [ ] Activate the Stripe account: business details, bank account for payouts, statement descriptor (such as `SOLDER SWITCH`), and the support email and phone number.
- [ ] Settings → Branding: logo and colours for the Checkout page.
- [ ] In **live mode**, Developers → Webhooks → Add endpoint:
  - URL: `https://yourdomain.com/stripe/webhook`
  - Events: `checkout.session.completed` **and** `checkout.session.expired`. The second puts stock back when a checkout is abandoned.
- [ ] Put the live keys in **production only**:
  ```ini
  STRIPE_SECRET=sk_live_…          # Developers → API keys (or a restricted key)
  STRIPE_WEBHOOK_SECRET=whsec_…    # the live endpoint's signing secret, not the CLI's one
  ```
- [ ] Your machine keeps the `sk_test_` key, and `stripe listen` keeps working locally.
- [ ] Check the endpoint's delivery log in the dashboard after the first real order: it should show 200 responses.

## 11. Queue worker and scheduler

- [ ] **Queue worker:** emails are queued, so without a worker none of them is sent.
  - Laravel Cloud: set `QUEUE_CONNECTION=cloud` and turn on managed queues. The `sqs` feature is already in `Cargo.toml`.
  - Elsewhere: keep `QUEUE_CONNECTION=database` and run `./solder-switch queue:work` as a second process. Restart it on every deploy.
- [ ] **Scheduler:** `stock:alert` runs daily at 08:00 UTC.
  - Laravel Cloud: turn on the Scheduler toggle.
  - Elsewhere: run `./solder-switch schedule:run` every minute (cron `* * * * *`, or the host's cron service).
  - If you ever run more than one web instance, add `.on_one_runner()` to the task in `src/console/mod.rs`, so admins get one email, not one per instance.
- [ ] Check the failed jobs table (`failed_jobs`) after launch. Failed emails end up there.

## 12. Your admin account

The admin is a flag on `users`, and new sign-ups are never admins.

- [ ] Register on the live site with your real email address, and verify it.
- [ ] Make that account an admin in the database console:
  ```sql
  UPDATE users SET is_admin = true WHERE email = 'you@yourdomain.com';
  ```
  (A nicer option for later: a `user:admin <email>` console command.)
- [ ] Add the real products in the admin, with photos, and mark two or three as **Featured** for the home page.
- [ ] Add the launch discount codes, if any.

## 13. Shop pages

A shop needs these before it takes money. Stripe asks for some of them when you activate the account, and Google asks for the privacy policy.

- [ ] **Shipping:** where you ship, the costs, how long building and delivery take (each board is handmade, so say so).
- [ ] **Returns and refunds:** the time window, the condition, who pays return postage, and how refunds are made (through Stripe).
- [ ] **Privacy policy:** what you collect (name, email, shipping address, orders, reviews; Google sign-in gives you name and email), who processes it (Stripe, the email provider, the host, Google), how long you keep it, and how to ask for a copy or deletion. Include GDPR wording if you sell to the EU or UK.
- [ ] **Terms of sale**, and a **contact** address.
- [ ] Link them from the site footer and the checkout.

## 14. Privacy and logs

- [ ] Some links carry secrets in their URL: password-reset tokens (`/reset-password/{token}?email=…`), email verification links and Google's OAuth `code`. Make sure the host's access logs, any analytics and any error tracker don't keep full URLs with query strings, or turn them off.
- [ ] Keep `.env` out of Git (it already is) and out of the Docker image (`.dockerignore`). Keep secrets only in the host's settings.
- [ ] Give each person and service its own credentials: the R2 token for one bucket only, a Stripe restricted key if you prefer.
- [ ] If you add error tracking (the `OTEL_*` lines in `.env.example` point at Sentry), check it doesn't record request bodies, which include passwords and addresses.

## 15. Launch-day check

On the live site, in a private window:

- [ ] Home page shows the featured keyboards; the shop, search and a product page with photos, zoom and "You might also like" all work.
- [ ] Sign up → verification email arrives → verify. Log out, then do "Forgot password" → reset email arrives → reset.
- [ ] Sign in with Google.
- [ ] **Real purchase:** buy the cheapest item with your own card, with a discount code if you have one. Check the success page, the confirmation email, the order in your account and in the admin, and that the stock went down.
- [ ] Mark it shipped in the admin, then refund it in the Stripe dashboard.
- [ ] `/up` returns 200, and the logs show no errors.
- [ ] Next morning: if anything is at or below the threshold, the low-stock email arrived at 08:00 UTC.

## 16. After launch

- [ ] Uptime monitor on `https://yourdomain.com/up` (UptimeRobot, Better Stack or the host's).
- [ ] Restore a database backup into a scratch database once, to prove the backups work.
- [ ] Watch the Stripe webhook delivery log and `failed_jobs` for the first week.
- [ ] Write the launch date and anything surprising in the roadmap's Notes.

---

## Appendix: production environment

Everything production needs, in one place. Values in `<>` are yours. Secrets go only in the host's settings, never in Git.

```ini
APP_NAME="Solder & Switch"
APP_ENV=production
APP_DEBUG=false
APP_KEY=<new base64 key>
APP_URL=https://<yourdomain.com>
LOG_CHANNEL=stderr
LOG_LEVEL=info

DB_CONNECTION=postgres
DATABASE_URL=<managed Postgres URL>

SESSION_DRIVER=database
CACHE_STORE=database
QUEUE_CONNECTION=database          # "cloud" on Laravel Cloud

PRODUCT_PHOTOS_DISK=s3
AWS_ACCESS_KEY_ID=<bucket token id>
AWS_SECRET_ACCESS_KEY=<bucket token secret>
AWS_DEFAULT_REGION=auto
AWS_BUCKET=<bucket>
AWS_ENDPOINT=https://<account-id>.r2.cloudflarestorage.com
AWS_URL=https://<images.yourdomain.com>

MAIL_MAILER=resend
RESEND_API_KEY=<re_…>
MAIL_FROM_ADDRESS=<orders@yourdomain.com>

STRIPE_SECRET=<sk_live_…>
STRIPE_WEBHOOK_SECRET=<live endpoint whsec_…>

GOOGLE_CLIENT_ID=<production client id>
GOOGLE_CLIENT_SECRET=<production client secret>

LOW_STOCK_THRESHOLD=3

# Not on Laravel Cloud, where the port is set for you:
SERVER_HOST=0.0.0.0
SERVER_PORT=8000
```
