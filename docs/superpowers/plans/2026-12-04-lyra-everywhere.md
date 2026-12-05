# Lyra Everywhere Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make every application screen follow the shadcn `base-lyra` style: square shapes, theme tokens only, shadcn components instead of hand-made boxes, Lyra typography and form layout.

**Architecture:** Theme-level safety net (`--radius: 0`, single `@theme`), three new CLI components (`field`, `item`, `empty`), then a per-area rework of application components and pages. No behaviour change: routes, Inertia `<Form>`s, `data-test` attributes and Rust tests stay as they are.

**Tech Stack:** React 19, Inertia v3, Tailwind v4, shadcn 4.24 (`base-lyra`, Base UI), Phosphor icons, Vite Plus (`vp`), Playwright (pre-installed) for visual checks.

**Spec:** `docs/superpowers/specs/2026-12-04-lyra-everywhere-design.md`

## Global Constraints

- Branch `fix/lyra-everywhere` (based on PR #6 `chore/update-shadcn`); PR title `fix: apply the Lyra style across the app`.
- Never hand-edit `resources/js/components/ui/*`; add/regenerate with `npx shadcn@latest add <name>` (`--overwrite` to regenerate).
- Under Base UI, every "group part" (`DropdownMenuLabel` / `Menu.GroupLabel`, `SelectLabel`, …) must sit inside its `…Group`, or the page goes blank.
- Keep every `data-test`, `tabIndex`, `name`, `autoComplete`, `ref` and Inertia `<Form>` prop unchanged.
- Colours: theme tokens only. Sole exception: the 2FA QR code keeps `bg-white` (scannability).
- Round only what Lyra keeps round: `Avatar` (its own `rounded-full`). No other `rounded-*`, no `shadow-*` in app code.
- `pages/Welcome.tsx` is out of scope.
- Descriptive copy uses the Lyra description style `text-xs/relaxed text-muted-foreground` (same as `CardDescription` / `FieldDescription`).
- Use `cn` from `@/lib/utils` in app code (as today).

**Style guard** (referenced by every task; run on the task's files, expect no output except the QR `bg-white`):

```bash
grep -nE "rounded-(xs|sm|md|lg|xl|2xl|3xl)|shadow-|(bg|text|border|stroke|decoration|fill|ring)-(red|green|neutral|zinc|gray|black|white)\b|#[0-9a-fA-F]{3,6}\b|\[var\(--" <files>
```

**Frontend checks** (referenced by every task): `npm run types:check && npm run check && npm run build` — all pass.

## Review Focus

1. Dark mode on every reworked screen: tokens must give readable contrast (QR inverted, destructive alert, status messages). → Task 7 screenshots both themes.
2. Log out from the user menu (sidebar and header variants) still posts and signs out; Settings menu item stays aligned after removing `block w-full`. → Task 7 clicks Log out in both variants.
3. Validation errors still render under each field after the `Field` migration (submit empty login, wrong current password). → Task 7 submits invalid forms.
4. Passkeys empty state vs. list with ≥1 passkey, and the "not supported" browser branch. → Task 7 screenshots the empty state; the list is checked with a seeded or registered passkey if the browser supports virtual authenticators, otherwise noted as not verified.
5. Sidebar collapsed: user menu opens to the left and is not clipped. → Task 7 screenshot.

---

### Task 1: Theme foundation and new components

**Files:**
- Modify: `resources/css/app.css`, `resources/views/app.html:32-33`, `resources/js/app.tsx:37`
- Create (CLI): `resources/js/components/ui/field.tsx`, `item.tsx`, `empty.tsx`

**Interfaces:**
- Produces: `Field, FieldGroup, FieldLabel, FieldDescription, FieldError, FieldSeparator, FieldSet, FieldContent, FieldTitle` from `@/components/ui/field`; `Item, ItemGroup, ItemSeparator, ItemMedia, ItemContent, ItemTitle, ItemDescription, ItemActions` from `@/components/ui/item`; `Empty, EmptyHeader, EmptyMedia, EmptyTitle, EmptyDescription, EmptyContent` from `@/components/ui/empty`.

- [ ] **Step 1:** `npx shadcn@latest add field item empty` (accept no overwrite of existing `label`/`separator`). Confirm the three files import from `@base-ui/react`/`cn` and contain `rounded-none`, not `rounded-md`.
- [ ] **Step 2:** In `app.css`, delete the starter-kit `@theme { … }` block (Instrument `--font-sans`/`--font-serif`, old `--radius-*`, duplicate `--color-*`); keep the shadcn `@theme inline` block as the only theme. Set `--radius: 0;` in `:root`.
- [ ] **Step 3:** Remove the two `fonts.bunny.net` lines from `app.html`.
- [ ] **Step 4:** In `app.tsx`, Inertia progress `color: 'var(--muted-foreground)'`.
- [ ] **Step 5:** Run frontend checks → pass. `grep -n "Instrument\|bunny" resources` → no output.
- [ ] **Step 6:** Commit `chore: single Lyra theme with square radius, add field/item/empty`.

### Task 2: Shared text primitives

**Files:**
- Modify: `components/input-error.tsx`, `components/text-link.tsx`, `components/heading.tsx`
- Create: `components/alert-status.tsx` (sibling of `alert-error.tsx`)
- Modify: `pages/auth/two-factor-challenge.tsx:118-126`, `pages/settings/profile.tsx:91-108`, `pages/auth/login.tsx:103-107`, `pages/auth/forgot-password.tsx:15-19`, `pages/auth/verify-email.tsx:13-23`

**Interfaces:**
- Consumes: `FieldError` (Task 1), `Alert, AlertDescription` (`ui/alert`).
- Produces:
  - `InputError({ message?: string, className?, ...HTMLAttributes<HTMLDivElement> })` — renders `<FieldError>` with the message, `null` when no message. Same import path/default export.
  - `textLinkClassName: string` exported from `text-link.tsx` = `'text-foreground underline decoration-border underline-offset-4 transition-colors hover:decoration-current'`; `TextLink` uses it.
  - `AlertStatus({ message }: { message: string })` default export — `<Alert>` with `CheckCircleIcon` and `<AlertDescription>{message}</AlertDescription>`.
  - `Heading` keeps its props; `default` title `font-heading text-lg font-medium`, `small` title `font-heading text-sm font-medium`, description `text-xs/relaxed text-muted-foreground`.

- [ ] **Step 1:** Implement the four primitives above.
- [ ] **Step 2:** Replace the inline link class strings in `two-factor-challenge.tsx` (the `<button>`) and `profile.tsx` (the re-send `<Link>`) with `textLinkClassName`.
- [ ] **Step 3:** Replace the four `text-green-600` status `div`s (login, forgot-password, verify-email, profile) with `<AlertStatus message={…} />`, keeping their conditions. Verify-email's `text-red-600` div (any other status) becomes `<Alert variant="destructive"><AlertDescription>{status}</AlertDescription></Alert>`.
- [ ] **Step 4:** Style guard on the touched files → no output. Frontend checks → pass.
- [ ] **Step 5:** Commit `fix: Lyra text primitives (errors, links, headings, status)`.

### Task 3: Auth layouts and forms

**Files:**
- Modify: `layouts/auth/auth-card-layout.tsx`, `auth-simple-layout.tsx`, `auth-split-layout.tsx`
- Modify: `pages/auth/login.tsx`, `register.tsx`, `forgot-password.tsx`, `reset-password.tsx`, `confirm-password.tsx`, `two-factor-challenge.tsx`, `verify-email.tsx`

**Interfaces:**
- Consumes: `Field*` (Task 1), `InputError`, `TextLink`, `AlertStatus` (Task 2).

- [ ] **Step 1: Layouts.** Card layout: `<Card>` without `rounded-xl` and without the custom `px-10`/`pt-8`/`py-8` overrides (header `text-center`, `CardTitle className="text-xl"` as in `login-03`). Simple layout: logo box without `rounded-md`, icon `text-foreground`. Split layout: left panel `bg-muted text-foreground border-r`, drop the `bg-zinc-900` overlay, logos `text-foreground`.
- [ ] **Step 2: Forms.** In each auth page: the outer `grid gap-6` becomes `<FieldGroup>`, each `grid gap-2` becomes `<Field>`, `Label` becomes `FieldLabel`, "Remember me" is `<Field orientation="horizontal">`, the footer sentence ("Don't have an account? …") becomes `<FieldDescription className="text-center">`. Errors stay `<InputError>`. Drop `mt-2`/`mt-4` hacks on buttons and errors (FieldGroup spacing handles it).
- [ ] **Step 3:** Style guard on the touched files → no output. Frontend checks → pass.
- [ ] **Step 4:** Commit `fix: Lyra auth layouts and forms`.

### Task 4: Settings pages

**Files:**
- Modify: `layouts/settings/layout.tsx`, `pages/settings/profile.tsx`, `pages/settings/security.tsx` (password form only), `pages/settings/appearance.tsx` (if it has local styling), `components/appearance-tabs.tsx`, `components/delete-user.tsx`

**Interfaces:**
- Consumes: `Field*`, `Heading`, `InputError`, `textLinkClassName`, `AlertStatus`; `ToggleGroup, ToggleGroupItem` (`ui/toggle-group`, read its Base UI `value`/`onValueChange` array API); `Alert, AlertTitle, AlertDescription`.

- [ ] **Step 1:** Profile and password forms → `FieldGroup`/`Field`/`FieldLabel`, drop `mt-1 block w-full` on inputs and `mt-2` on errors.
- [ ] **Step 2:** `AppearanceToggleTab` → `ToggleGroup` with one item per appearance (icon + label), selected = current appearance, change calls `updateAppearance`; keep the component name, default export and `className` prop.
- [ ] **Step 3:** `DeleteUser`: the red box becomes `<Alert variant="destructive">` with `WarningIcon`, title "Warning", description "Please proceed with caution, this cannot be undone."; the "Delete account" dialog trigger sits below the alert. Dialog form → `Field`.
- [ ] **Step 4:** Settings layout: nav keeps `Button variant="ghost"`; active state `bg-muted` stays (token).
- [ ] **Step 5:** Style guard on the touched files → no output. Frontend checks → pass.
- [ ] **Step 6:** Commit `fix: Lyra settings pages`.

### Task 5: Passkeys and two-factor

**Files:**
- Modify: `components/manage-passkeys.tsx`, `passkey-item.tsx`, `passkey-register.tsx`, `two-factor-setup-modal.tsx`, `two-factor-recovery-codes.tsx`, `manage-two-factor.tsx` (if styled)

**Interfaces:**
- Consumes: `Item*`, `Empty*`, `Field*` (Task 1), `Badge` (`ui/badge`), `InputError`.

- [ ] **Step 1:** `ManagePasskeys`: list → `<ItemGroup className="border">` with `<ItemSeparator />` between `PasskeyItem`s; empty → `<Empty className="border">` with `EmptyMedia variant="icon"` (`KeyIcon`), `EmptyTitle` "No passkeys yet", `EmptyDescription` "Add a passkey to sign in without a password".
- [ ] **Step 2:** `PasskeyItem` renders an `<Item>`: `ItemMedia variant="icon"` (`KeyIcon`), `ItemContent` with `ItemTitle` (name + `<Badge variant="outline">{authenticator}</Badge>`) and `ItemDescription` (added / last used), `ItemActions` holding the existing delete `Dialog`. Props and `onDelete` contract unchanged.
- [ ] **Step 3:** `PasskeyRegistration` form: `border bg-muted/50 p-4` (no radius), `FieldGroup`/`Field`/`FieldLabel`/`FieldDescription` ("A name helps you identify this passkey later."), drop `border-foreground/20` on the input.
- [ ] **Step 4:** 2FA modal: `GridScanIcon` square, no `shadow-sm`; QR frame without `rounded-lg` (keep `bg-white` + dark invert); the "or, enter the code manually" separator text `text-xs text-muted-foreground`; manual key box without `rounded-xl`. Recovery codes block without `rounded-lg`, `text-xs`.
- [ ] **Step 5:** Style guard on the touched files → only the QR `bg-white`. Frontend checks → pass.
- [ ] **Step 6:** Commit `fix: Lyra passkeys and two-factor components`.

### Task 6: App shell, dashboard and error page

**Files:**
- Modify: `components/user-info.tsx`, `app-header.tsx`, `nav-user.tsx`, `user-menu-content.tsx`, `nav-footer.tsx`, `app-logo.tsx`, `app-content.tsx`, `pages/dashboard.tsx`, `pages/Error.tsx`

**Interfaces:**
- Consumes: `Avatar*`, `Button`, `Card` from `ui/`.

- [ ] **Step 1:** `UserInfo` and the header avatar: `<Avatar>` and `<AvatarFallback>` without class overrides (Lyra defaults). Header avatar trigger `Button variant="ghost" size="icon"` without `rounded-full`.
- [ ] **Step 2:** `AppHeader`: `activeItemStyles` → `'bg-accent text-accent-foreground'`; active underline `bg-foreground`; right-nav `<a>` becomes `<Button variant="ghost" size="icon" nativeButton={false} render={<a … />}>`; mobile trigger without fixed `h-[34px] w-[34px]`; borders `border-b` (default border token); breadcrumb bar `text-muted-foreground`; logo `text-foreground`.
- [ ] **Step 3:** `NavUser`: drop `rounded-lg` on `DropdownMenuContent`. `UserMenuContent`: drop `block w-full` on the `Link`s and `mr-2` on icons; keep `DropdownMenuLabel` inside its `DropdownMenuGroup`.
- [ ] **Step 4:** `NavFooter` links `text-sidebar-foreground/70 hover:text-sidebar-foreground`; `AppLogo` box without `rounded-md`, icon `text-sidebar-primary-foreground`.
- [ ] **Step 5:** `AppContent` header-variant `<main>` without `rounded-xl`. Dashboard: the three tiles and the large panel become `<Card className="relative aspect-video p-0">` (large one keeps `min-h-[100vh] flex-1 md:min-h-min`), outer wrapper without `rounded-xl`, `PlaceholderPattern` stroke `stroke-foreground/20`.
- [ ] **Step 6:** `Error.tsx`: `bg-background text-foreground`, separator `border-border`, message `text-muted-foreground`.
- [ ] **Step 7:** Style guard on the whole app (command from Global Constraints over `resources/js --include=*.tsx`, excluding `components/ui/` and `pages/Welcome.tsx`) → only the QR `bg-white`. Frontend checks → pass.
- [ ] **Step 8:** Commit `fix: Lyra app shell, dashboard and error page`.

### Task 7: Full verification and PR

**Files:** none committed (screenshots go to the scratchpad).

- [ ] **Step 1:** `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` → all pass; frontend checks → pass.
- [ ] **Step 2:** Run the app (use the `run` skill: start the local Postgres 16 cluster, `.env` from `.env.example`, `cargo run -- migrate`, `npm run build`, `cargo run`), register a user.
- [ ] **Step 3:** Playwright, light and dark (`deviceScaleFactor: 1`), screenshot and inspect: login (also submitted empty → errors under fields), register, forgot password, dashboard sidebar expanded and collapsed with user menu open, header layout if reachable, Profile, Security (2FA modal step 1 and 2, recovery codes, passkeys empty state, add-passkey form), Appearance (toggle switches theme), delete-account dialog, a toast. Then click Log out → lands on a guest page. Collect browser console errors → none.
- [ ] **Step 4:** Fix anything found in the owning task's files, re-run checks, commit.
- [ ] **Step 5:** Push `fix/lyra-everywhere`; open the PR against `chore/update-shadcn` if PR #6 is still open (else `main`), title `fix: apply the Lyra style across the app`, body listing the changes, the inventory items the handoff missed, and the screenshots checklist.
