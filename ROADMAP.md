# Solder & Switch: Roadmap

An online store for handmade keyboards, built with Laravel Rust (beta), Inertia, React and shadcn/ui.
It's also a **Rust refresher**: you write the code, and each stage teaches a few Rust ideas.

Tick a box (`[x]`) when a step is done. A task is done when all its steps are.

---

## How to use this guide

Each stage has four parts:

- **Read first**: framework docs to read before you start. They're Markdown files on your Mac, matching the exact version you installed:
  ```sh
  sh .agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh
  # → ~/.cargo/registry/src/index.crates.io-…/laravel-rust-0.1.5/docs
  ```
  Below, `docs/models.md` means that folder's `models.md`.
- **Rust concepts**: the language ideas the stage uses, linked to [The Rust Book](https://doc.rust-lang.org/book/).
- **Steps**: the checklist.
- **Try it yourself**: small challenges. Do these before looking anything up.
- **Done when**: how you know the stage works.

Tips:
- Read the code the framework generated (`src/`, `tests/`, `database/`) before writing your own. It's the best example of the house style.
- `AGENTS.md` lists the project's conventions and commands.
- Write the test first when you can: `cargo test name_of_test` runs just one.
- Stuck? Read the compiler error slowly, top to bottom. Rust's errors usually tell you the fix.

---

## Ground rules

- **Never handle card numbers.** Payments go through Stripe Checkout (Stripe's hosted page).
- **Prices are whole cents** (`12999` = $129.99), never decimals.
- **Orders keep a copy of the price paid**, so later price changes don't rewrite history.
- **Easy to move to PHP Laravel later:** keep logic in handlers and models, send simple props to pages, write "visit this page, expect this" tests.
- **Postgres everywhere**: in Docker for development, managed Postgres in production.

---

## Stage 0: Setup

**Read first:** `docs/installation.md`, `docs/structure.md`, `docs/configuration.md`, `docs/database.md`, `docs/routing.md`, `docs/handlers.md`, `docs/inertia.md`, `docs/authentication.md`, `docs/authorization.md`, `docs/testing.md`

**Rust concepts**
- Modules and `pub`, `mod`, `use`: how `src/` is wired together ([ch. 7](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html))
- `Result` and the `?` operator ([ch. 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html))
- `async fn` and `.await`: every handler is async ([ch. 17](https://doc.rust-lang.org/book/ch17-00-async-await.html))
- Attributes and derive macros, such as `#[model]` and `#[derive(Authenticatable)]`

**Steps**
- [x] **Git**
  - [x] `git init`
  - [x] Check `.gitignore` keeps out `.env`, `target/` and `node_modules/`
  - [x] First commit of the fresh app
- [x] **Database: Postgres in Docker**
  - [x] `compose.yaml` with Postgres 17 (database `solder_switch`, port 5432, this machine only)
  - [x] Point `.env` and `.env.example` at it
  - [x] Tests use their own `solder_switch_test` database (set in `src/testing.rs`)
  - [x] `docker compose up -d` to start the database
  - [x] `laravel migrate` to create the tables
  - [x] `laravel db:seed` to add the test user
- [x] **Run it**
  - [x] `laravel dev`, and check http://localhost:8000 loads
  - [x] `laravel route:list` shows the routes you expect
  - [x] `cargo test` passes
- [x] **shadcn/ui**
  - [x] `npx shadcn init`
  - [x] Add components: button, card, input, label, spinner
  - [x] Check the frontend still type-checks and builds (`npm run types:check`, `npm run build`)
- [x] **Login**
  - [x] Handler module `src/http/handlers/session.rs`: `create` (show form), `store` (log in), `destroy` (log out)
  - [x] Private `/dashboard` for logged-in users
  - [x] Limit failed logins (5 a minute)
  - [x] React pages: `auth/Login.tsx`, `Dashboard.tsx`
  - [x] Tests in `tests/auth.rs`: guest redirect, login, wrong password, logout, login limit, remember me (written; run `cargo test --test auth`, then tick)
  - [x] Turn on Inertia history encryption, so Back after logout can't show the dashboard (`docs/authentication.md`, "Logging out")
  - [x] Optional: "Remember me" checkbox (`attempt(...).remember(bool)`)
  - [x] Dashboard uses the shared layout and links back home
- [x] **Admin access**
  - [x] Migration: `is_admin` column on `users` (default false)
  - [x] Add the field to the `User` struct (`#[default]`, so sign-up never makes admins)
  - [x] Seeder makes the test user an admin
  - [x] Only admins can reach `/admin`: `AdminPolicy::view_dashboard` in `src/models/user.rs`
  - [x] Admin button on the dashboard, shown only to admins
  - [x] Tests in `tests/admin.rs`: guest → login, user → 403, admin gets in, new sign-ups aren't admins
- [x] **Home page**
  - [x] Replace the welcome page with a simple Solder & Switch home page
  - [x] Header with the shop name and a Log in / Dashboard link
- [x] **Wrap up**
  - [x] `cargo test`, `cargo clippy --all-targets`, `npm run check` all pass
  - [x] Commit Stage 0

**Try it yourself**
- Before writing the login: trace the welcome page end to end. Route in `src/routes/web.rs` → handler → `inertia::render` → React page. Explain each hop out loud.
- Remove a `?` from a handler and read the compiler error. Why does it want the `Result` handled?
- Write the "guest is redirected to /login" test **before** adding the route. Watch it fail, then make it pass.

**Done when:** you can log in as the test user, see the dashboard, log out, and a non-admin gets a 403 at `/admin`. All checks pass.

## Stage 1: Catalog

**Read first:** `docs/migrations.md`, `docs/schema.md`, `docs/models.md`, `docs/factories.md`, `docs/seeding.md`, `docs/queries.md`, `docs/validation.md`, `docs/filesystem.md`, `docs/pagination.md`

**Rust concepts**
- Structs and `impl` blocks ([ch. 5](https://doc.rust-lang.org/book/ch05-00-structs.html))
- `Option` for things that may be missing, such as a product with no photo ([ch. 6.1](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html))
- Ownership and borrowing: `String` vs `&str` ([ch. 4](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html))
- Unit tests with `#[test]` ([ch. 11](https://doc.rust-lang.org/book/ch11-01-writing-tests.html))

**Steps**
- [x] **Database**
  - [x] Migration: `products` (name, slug, description, price in cents, stock, published, timestamps)
  - [x] `Product` model and factory in `src/models/product.rs` (route key is `slug`; factory states `published()`, `out_of_stock()`)
  - [x] Seeder with a few sample keyboards: `database/seeders/products.rs`
- [x] **Public pages**
  - [x] `/products` lists published products (name, price, photo placeholder)
  - [x] `/products/{slug}` shows one product; unknown or unpublished slug gives 404
  - [x] Format cents as money (`12999` → `$129.99`): `formatPrice` in `resources/js/lib/money.ts`
  - [x] Shared `SiteLayout` (header + footer) and a Shop link in the header
- [x] **Admin pages**
  - [x] Admin shell: sidebar (one `navigation` list in `layouts/admin-layout.tsx`), breadcrumbs, flash messages
  - [x] `ensure_admin` middleware guards every `/admin` route
  - [x] Dashboard with stat cards (products, published, out of stock; orders and revenue later)
  - [x] `/admin/products`: list every product, including unpublished ones
  - [x] Add a product (form + validation)
  - [x] Edit a product
  - [x] Delete a product (with a confirm step)
- [x] **Validation**
  - [x] Name required, price above 0, stock 0 or more
  - [x] Slug unique, made from the name (filled in as you type; editable)
- [x] **Photos**
  - [x] Migration: `photo_path` column
  - [x] Upload a photo on the admin form (preview, replace, remove; JPEG/PNG/WebP/GIF up to 4 MB)
  - [x] Show it on the product pages and as a thumbnail in the admin table
  - [x] Storage disk set by `PRODUCT_PHOTOS_DISK` (`public` in development; S3 or Cloudflare R2 later)
  - [x] Tests in `tests/product_photos.rs`
- [x] **Tests**
  - [x] Guests see only published products (`tests/products.rs`)
  - [x] Only admins can add, edit or delete (`tests/admin_products.rs`)
  - [x] Invalid input shows errors (`tests/admin_products.rs`)

**Try it yourself**
- Write `fn format_price(cents: u32) -> String` with unit tests first: `0`, `5`, `100`, `12999`, `100000`. Where does it belong: Rust, React, or both?
- Write `fn slugify(name: &str) -> String` (`"Corne V4 (Hotswap)"` → `"corne-v4-hotswap"`). Why does it take `&str` but return `String`?
- Should `price` be `u32`, `i32` or `i64`? Check what the schema builder's integer columns map to, then decide.

**Done when:** you can add, edit and delete a product as admin, and a guest sees only published ones at `/products`, with prices formatted correctly.

## Stage 2: Cart

**Read first:** `docs/session.md`, `docs/requests.md`, `docs/responses.md`, `docs/inertia.md` (shared data, flash messages)

**Rust concepts**
- `Vec` and `HashMap` ([ch. 8](https://doc.rust-lang.org/book/ch08-00-common-collections.html))
- Iterators and closures: `iter`, `map`, `filter`, `sum` ([ch. 13](https://doc.rust-lang.org/book/ch13-02-iterators.html))
- `serde`'s `Serialize` and `Deserialize`: the cart lives in the session, so it must turn into data and back
- `Option` methods: `map`, `unwrap_or`, `entry().or_insert()`

**Steps**
- [x] **Cart basics** (stored in the session)
  - [x] Add to cart from the product page
  - [x] Change quantity
  - [x] Remove an item
- [x] **Cart page**
  - [x] Line totals and a grand total
  - [x] Empty-cart message
- [x] **Rules**
  - [x] Can't add more than what's in stock
  - [x] Unpublished or deleted products drop out of the cart
- [x] **Header**
  - [x] Cart count shown on every page (shared Inertia prop)
  - [x] Cart drawer (shadcn `Sheet`) from the header; opens by itself after "Add to cart"
- [x] **Tests**
  - [x] `Cart` unit tests in `src/models/cart.rs` (`cargo test --lib`)
  - [x] Add, update, remove; totals are right; stock limit holds (`tests/cart.rs`)

**Try it yourself**
- Model the cart as `HashMap<u64, u32>` (product id → quantity). Write `add`, `set_quantity` and `remove` as methods on a `Cart` struct, with unit tests, before touching any handler.
- Compute the cart total with one iterator chain, no `for` loop.
- What should happen when quantity is set to `0`? Decide, then write the test.

**Done when:** you can add items, change quantities and remove them; totals are right, and you can't go over the stock.

## Stage 3: Checkout and payment (Stripe)

**Read first:** `docs/http-client.md`, `docs/csrf.md` (webhooks come from outside, without a CSRF token), `docs/errors.md`, `docs/configuration.md` (adding your own settings); Stripe's Checkout and webhooks guides

**Rust concepts**
- `serde` with nested structs, to read Stripe's JSON
- Custom error types with `thiserror`, and turning errors into responses ([ch. 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html))
- `enum`s for Stripe event types, with a catch-all for the ones you ignore ([ch. 6](https://doc.rust-lang.org/book/ch06-00-enums.html))

**Steps**
- [x] **Stripe setup**
  - [x] Stripe account in **test mode** (sandbox "solder and switch sandbox")
  - [x] Stripe CLI installed and logged in (`stripe login`)
  - [x] Keys in `.env`, never committed; empty entries in `.env.example`; `StripeConfig` in `src/config/services.rs` (the app won't start without them)
- [x] **Orders** (brought forward from Stage 4, so payments have something to mark paid)
  - [x] Migrations: `orders` and `order_items`
  - [x] `Order` (`Pending` / `Paid`) and `OrderItem` in `src/models/order.rs`; items copy the name and price
- [x] **Checkout**
  - [x] "Checkout" on the cart page saves a pending order and creates a Stripe Checkout session (`src/stripe.rs`)
  - [x] Send the customer to Stripe's page (`inertia::location`)
  - [x] Success page (`/checkout/success`) empties the cart and waits for the webhook; cancelling returns to `/cart`
- [x] **Webhook** (`POST /stripe/webhook`, CSRF off for that route only)
  - [x] Endpoint that receives `checkout.session.completed`
  - [x] Verify Stripe's signature (HMAC-SHA256, 5-minute window)
  - [x] Mark the order paid and take stock in one transaction; ignore repeat events
- [x] **Testing**
  - [x] Full flow with Stripe's test cards (`stripe listen --events checkout.session.completed,checkout.session.expired --forward-to localhost:8000/stripe/webhook`; card `4242 4242 4242 4242`)
  - [x] Unit tests for the signature check and event parsing in `src/stripe.rs` (`cargo test --lib`)
  - [x] Tests with a faked Stripe response and signed webhooks (`tests/checkout.rs`)

**Try it yourself**
- Define `enum StripeEvent { CheckoutCompleted(Session), Other }` and parse sample JSON from Stripe's docs into it in a unit test.
- Why must the webhook verify Stripe's signature? Write down what an attacker could do without it.
- Stripe can send the same event twice. Make a test that sends it twice and checks the order is paid only once.

**Done when:** a test-card payment on Stripe's page comes back to your success page, and the order shows as paid only after the webhook arrives.

## Stage 4: Orders

**Read first:** `docs/model-relationships.md`, `docs/database.md` (transactions), `docs/queries.md` (locking), `docs/authorization.md` (policies)

**Rust concepts**
- `enum` + `match` for order status, and exhaustive matching ([ch. 6.2](https://doc.rust-lang.org/book/ch06-02-match.html))
- `impl` methods on an enum, such as `fn can_ship(&self) -> bool`
- Transactions with async closures

**Steps**
- [x] **Database**
  - [x] Migration: `orders` and `order_items` (done early, in Stage 3)
  - [x] Copy the product name and price into each order item (done early, in Stage 3)
  - [x] Migration: `tracking_number` and `shipped_at` on `orders`
  - [x] Order status `enum`: `Pending` → `Paid` → `Shipped` → `Delivered` (plus `Cancelled`), with `can_become` / `transition_to` in `src/models/order.rs`
- [x] **Customer pages**
  - [x] Order history at `/orders` (paid orders only; unpaid checkouts aren't listed), linked from the dashboard
  - [x] Order detail (only your own: another customer's order gives 404)
- [x] **Admin pages**
  - [x] List orders, filter by status (`/admin/orders?status=paid`), with counts
  - [x] Mark as shipped with a tracking number, mark delivered, cancel (puts the stock back; refund in Stripe)
  - [x] Dashboard: orders to ship and revenue
- [x] **Stock**
  - [x] Set stock aside at checkout, in a transaction with the product rows locked (`lock_for_update`)
  - [x] Handle two people buying the last one: the second checkout waits for the lock, then gets "just sold out"
  - [x] Checkout sessions expire after 31 minutes; `checkout.session.expired` cancels the order and puts the stock back
- [x] **Tests**
  - [x] Status changes: unit tests in `src/models/order.rs` (`cargo test --lib`)
  - [x] Stock, the last one, expiry (`tests/checkout.rs`); customers see only their own orders (`tests/orders.rs`); admin (`tests/admin_orders.rs`)

**Try it yourself**
- Write `fn next(self) -> Result<OrderStatus, InvalidTransition>` so `Delivered → Shipped` is impossible. Unit-test every allowed and forbidden move.
- Add a new status variant and see where the compiler makes you handle it. That's exhaustive `match` working for you.
- Why copy the price into `order_items` instead of joining to `products`? Write a test that proves it matters.

**Done when:** a paid order shows in your history, the admin can ship it, stock went down by the right amount, and customers can't see each other's orders.

## Stage 5: Extras

**Read first:** `docs/queues.md`, `docs/mail.md`, `docs/notifications.md`, `docs/scheduling.md`, `docs/passwords.md`, `docs/verification.md`, `docs/search.md`, `docs/rate-limiting.md`

**Rust concepts**
- Traits: define shared behaviour, such as a `Discount` trait with percent and fixed versions ([ch. 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html))
- Generics and trait bounds ([ch. 10.1](https://doc.rust-lang.org/book/ch10-01-syntax.html))
- Background work: jobs that run outside the request

**Steps**
- [x] **Emails** (queued; `MAIL_MAILER=log` writes them to the `laravel dev` terminal until there's a mail provider)
  - [x] Order confirmation, queued by the paid webhook (`src/mail.rs`, `resources/views/mail/order-confirmation.html`)
  - [x] Shipped, with tracking, queued by "Mark shipped"
  - [x] Previews for admins: "Emails" card on each admin order page
  - [x] Tests with `mail::fake()` (`tests/order_emails.rs`)
- [x] **Customer accounts**
  - [x] Sign up (`/sign-up`, tests in `tests/registration.rs`)
  - [x] Link guest orders to an account by email, but only once the email is verified (otherwise anyone could sign up with someone else's email and see their orders)
    - [x] Email verification (`docs/verification.md`): a link on sign-up and on changing the email; a "Verify your email" banner with "Send a new link" on account pages; expired links ask for a new one
    - [x] Guest orders with that email join the account when it's verified, on Google login (Google verified it), and when a guest order is paid by an already-verified account's email
    - [x] Tests (`tests/email_verification.rs`)
  - [x] Forgot password (`docs/passwords.md`; the login page already links to `/forgot-password`)
    - [x] `/forgot-password`: enter your email, get a reset link; the same message whether or not the account exists
    - [x] `/reset-password/{token}`: choose a new password; an expired or used link sends you back to ask for a new one
    - [x] The reset email goes out through the queue (`MAIL_MAILER=log` for now); links last 60 minutes and work once
    - [x] Works for Google-only accounts too, as another way to set a first password
    - [x] Tests (`tests/password_reset.rs`)
  - [x] Sign in with Google (`docs/social-login.md`): replace the disabled button; link to an existing account only when Google says the email is verified
- [x] **Linked accounts** (several sign-in methods on one account, like Better Auth's account linking)
  - [x] `social_accounts` table (user, provider, provider id; unique per provider id, one of each provider per user) instead of the docs' single `provider` column on `users`
  - [x] Settings → "Connected accounts": connect Google (and later GitHub or others) while logged in, and disconnect them
    - [x] Move `/auth/{provider}/redirect` and `/callback` out of the guest-only group; when someone is logged in, the callback links Google to them instead of logging in (one redirect URI in Google, no second callback)
    - [x] Refuse a Google account that's already linked to someone else, and a second Google account on the same user
    - [x] Settings shows how you sign in: Google connected or not, password set or not
  - [x] Never remove the last way in: can't disconnect the only provider when the account has no password
  - [x] "Set a password" in Settings for accounts that signed up with Google (no current-password field; the column is already nullable)
  - [x] Tests: connect, already-linked elsewhere, disconnect, last-way-in refusal, set a password then log in with it
- [x] **Customer dashboard**
  - [x] A real account page in the shop's layout: recent orders, order status at a glance, account details (`/dashboard`, tabs in `layouts/account-layout.tsx`)
  - [x] Account menu in the header (Overview, Orders, Settings, Admin for admins, Log out)
  - [x] Edit name and email at `/account` (a changed email is no longer verified), change password (needs the current one; signs out other devices)
  - [x] Tests (`tests/account.rs`)
- [x] **Dark mode**
  - [x] Light / dark / system toggle in the shop header, the admin top bar and the login pages (`components/appearance-toggle.tsx`)
  - [x] Remembered in `localStorage`; a script in `resources/views/app.html` applies it before the first paint (no white flash)
- [x] **Discount codes**
  - [x] Codes table (percent or fixed, expiry): `discount_codes` (code, kind, value, last day), and each order keeps a copy of its code and discount
  - [x] Apply at the cart: enter a code (any case), see it in the summary, remove it; expired or deleted codes drop out
  - [x] Stripe charges the same total: a one-off coupon for exactly the order's discount; a discount never brings a total under Stripe's 50-cent minimum
  - [x] Discount on the order pages, the success page and the confirmation email
  - [x] Admin → Discount codes: list (with how many paid orders used each), add, delete
  - [x] Tests (`tests/discount_codes.rs`)
  - [ ] Later: usage limits (once per customer, a total cap) and a minimum order amount
- [x] **Customers in the admin**
  - [x] Admin → Customers: everyone with an account, newest first, search by name or email; paid orders and total spent, Admin / Google / Unverified badges
  - [x] Customer page: their orders (linking to the admin order), reviews, how they sign in, email verified or not
  - [x] Make admin / Remove admin, with a confirmation; admins can't remove their own access, so there's always one left
  - [x] Tests (`tests/admin_customers.rs`)
- [x] **Reviews**
  - [x] Only customers who bought the product can review it: an order with it that has shipped or been delivered (paid-but-unshipped, cancelled and unpaid don't count)
  - [x] One review per customer per product (1–5 stars and text); they can edit or delete it
  - [x] Product page: average rating near the price, and the reviews with "Ada L."-style names so full names aren't published
  - [x] Tests (`tests/reviews.rs`)
  - [ ] Later: stars on the shop's product cards; admin can remove a review
- [x] **Low-stock alert**
  - [x] Daily scheduled task that emails you: `stock:alert` at 08:00 UTC (`src/console/low_stock.rs`), to every admin, only when something is low
  - [x] Lists published keyboards with `LOW_STOCK_THRESHOLD` (default 3) or fewer left, sold-out first, each linking to its edit page
  - [x] Tests (`tests/low_stock.rs`)
  - [ ] In production: run the scheduler every minute (cron `schedule:run`, or the host's scheduler) and a queue worker for the emails
- [x] **Search**
  - [x] Search products by name and description: Postgres full-text search (`#[search(full_text)]`, the framework's `database` search engine, `english` stemming so "switch" finds "switches"), best matches first, published products only
  - [x] Search box on the shop page (`/products?q=…`), with the match count, a Clear link and a "no matches" message
  - [x] Tests (`tests/search.rs`)
  - [ ] Later: typo tolerance (`pg_trgm` trigrams, or Meilisearch/Typesense), a search box in the header, search by meaning (vector search)
- [ ] **Photo sizes** (written and tested; run `laravel migrate`, then `laravel photos:resize` for photos you already uploaded, then tick)
  - [ ] Each upload gets two resized JPEG copies in a queued job (`ResizeProductPhoto`, `src/images.rs`, the `image` crate): small (800 px) for cards, thumbnails, the cart and the admin; large (1600 px) for the product page and zoom
  - [ ] Phone photos are turned upright (EXIF orientation); re-encoding drops their metadata, such as GPS location; transparency becomes white; images are never enlarged
  - [ ] Pages show the original until the copies exist; deleting a photo deletes its copies
  - [ ] `photos:resize` queues resizing for photos that have no copies yet (safe to run again)
  - [ ] Tests (`tests/product_photos.rs`, and unit tests in `src/images.rs`)
  - [ ] Later: WebP or AVIF copies (needs libwebp or an AVIF encoder; the `image` crate only writes lossless WebP, which is bigger than JPEG for photos); keep originals on a private disk, since they still carry their metadata
  - [x] Several photos per product: one **main image** (used on the shop list, cart and thumbnails) plus **other images** shown as a gallery on the product page
    - [x] `product_photos` table (product, path, position); the main image is the first, or one marked as main
    - [x] Admin: upload several at once, reorder, pick the main image, delete one (at most 10 per product)
    - [x] Move the current `photo_path` into the new table (a migration that copies it), then drop the old column
    - [x] Product page gallery: thumbnails to switch photos, click to zoom (full-screen, arrows and ←/→ keys)
    - [x] Tests (`tests/product_photos.rs`)
- [x] **Product page and discovery**
  - [x] "You might also like": up to 4 other keyboards on the product page: the ones most often bought with it (paid, shipped or delivered orders), then featured ones, then the newest; published only
  - [x] Featured products: a "Featured" checkbox on the admin form and a badge in the admin list (`products.featured`); the home page's "On the bench" section shows 3 keyboards, featured first, topped up with the newest (replaces the hardcoded "first batch" cards)
  - [x] Shared `components/product-card.tsx` for the shop, the home page and the suggestions
  - [x] Tests (`tests/discovery.rs`)

**Going live:** follow [`docs/going-live.md`](docs/going-live.md), a step-by-step guide with every production setting. The items below match its sections; tick them here as you finish each one.

- [ ] **Database**
  - [ ] Managed Postgres in production
- [ ] **Deploy**
  - [x] Dockerfile (multi-stage: build with Rust and Node, run a small image): `Dockerfile` and `.dockerignore`; the image is about 240 MB, runs as a non-root user, and passed a smoke test (migrations, pages, assets, `/up`)
  - [ ] Pick a host: Railway or Laravel Cloud
  - [ ] Run `migrate --force` on every deploy
- [ ] **Production settings**
  - [ ] `APP_ENV=production`, `APP_DEBUG=false`
  - [ ] A new `APP_KEY`, the real `APP_URL`
  - [ ] Trust the host's proxy (for `https` links and real visitor IPs)
- [ ] **Photo storage**
  - [ ] Add the `s3` feature to `laravel-rust` in `Cargo.toml`
  - [ ] Create the bucket (S3 or Cloudflare R2) with public read for product photos
  - [ ] Set `PRODUCT_PHOTOS_DISK=s3` and the `AWS_*` variables (`AWS_ENDPOINT` and `AWS_URL` for R2)
- [ ] **Domain**
  - [ ] Check the name is free, buy the domain, point it at the host
- [ ] **Email**
  - [ ] Pick a provider (such as Resend: `MAIL_MAILER=resend` and `RESEND_API_KEY`), verify the sending domain, set `MAIL_FROM_ADDRESS`
- [ ] **Payments**
  - [ ] Full test run, then switch Stripe to live mode
  - [ ] Dashboard → Developers → Webhooks: add `https://<domain>/stripe/webhook` for `checkout.session.completed` and `checkout.session.expired`, and put its `whsec_` secret in production's `STRIPE_WEBHOOK_SECRET`
  - [ ] Live `STRIPE_SECRET` (`sk_live_...`) in production only
- [ ] **Google sign-in**
  - [ ] Add the production redirect URI (`https://<domain>/auth/google/callback`) and publish the consent screen (out of Testing)
- [ ] **Queue worker and scheduler**
  - [ ] A queue worker for the emails, and `schedule:run` every minute for the low-stock alert
- [ ] **Admin account**
  - [ ] Register on the live site, then make that account an admin with SQL (never run `db:seed` in production: it creates a test admin); add later admins from Admin → Customers
- [ ] **Shipping and shop pages** (written and tested; run `laravel migrate`, then tick)
  - [ ] Checkout collects a US shipping address on Stripe's page and charges a flat `SHIPPING_RATE` ($15 by default) per order; the cart shows it, and order totals include it
  - [ ] The paid webhook saves the address on the order (`shipping_address`, a JSON column); the admin order page, the customer's order page, the success page and the confirmation email show it
  - [ ] `/shipping`, `/returns` (30 days, unused) and `/privacy`, linked from the footer; the shipping page reads the real rate, and the contact address is `MAIL_FROM_ADDRESS`
  - [ ] Tests (`tests/checkout.rs`, `tests/cart.rs`, `tests/policies.rs`)
  - [ ] Before launch: read the three pages and adjust them to your business (build times, any legal wording your state needs); add terms of sale if you want them

**Try it yourself**
- Build the Docker image locally and run it against your Docker Postgres before deploying anywhere.
- Compare the release binary's size and start time with the debug build.

**Done when:** the shop runs on a public URL over HTTPS, and a real (small) purchase goes through end to end.

## Later

- [ ] **Stay or move**
  - [ ] Decide whether to stay on Laravel Rust or move to PHP Laravel
  - [ ] If moving: port handlers and models; the React pages and the database carry over

---

## Notes

Decisions, problems and things learned go here, newest first.

- 2026-12-04: Stage 0 done. Admins are a flag on `users` checked by `AdminPolicy`; new sign-ups are never admins.
- 2026-12-03: Development database is Postgres 17 in Docker (`compose.yaml`), so it matches production. Tried SQLite first, then switched.
- 2026-12-03: Named the project Solder & Switch. Created with `laravel new --rust`.
