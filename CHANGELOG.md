# Changelog

## v0.1.9

- **Fixed: double presses in mod menus.** With several mods installed, one tap of an arrow key,
  Enter, the D-pad or A / Cross could count twice (moving two rows, or selecting and then closing
  the menu). Built on VIper 08494111, which stops the controller copy that older mods needed from
  being read a second time; one updated mod with a menu fixes it for every mod menu.

## v0.1.8

- **New controller chord: View + D-pad down** (hold it, 600 ms) opens the mod menus, instead of L3 + R3, which also is the game's focus mode. Change it with `pad_menu_chord` under `[viper]` in this mod's settings (for example `"L3+R3"` for the old one), and `pad_menu_hold_ms` for the hold time. Every mod uses the same chord. Arrow keys and controller buttons count once in menus. New: `game_language` under `[viper]` runs the game in any of its 13 languages, Japanese included (VIper 3b3fe10f).

## v0.1.7

- **Controller menus work alongside every other mod**: **L3 + R3** opens the newest mod's "VIper Mods" picker even when older mods are installed, and while any mod menu is open the game gets no controller or menu-key input at all (B no longer punches, D-pad up no longer opens the phone) until you let go of the buttons. Native DualSense under every runtime, LARP included (VIper 707533a1).

## v0.1.6

- **Controller menus**: this mod's menu now works with a controller, a native DualSense included. Press **L3 + R3** to open it (with several mods, pick it in the "VIper Mods" list); the D-pad or left stick moves, A / Cross selects, B / Circle goes back, LB / RB change pages, and L3 + R3 closes it. `[viper] pad_menu = false` in its settings turns this off (VIper aa18256e).

## v0.1.5

- **Fix: no more crash when the menu opens.** The previous release was built on a VIper menu change (text that shrinks to fit) that made the game crash with a "device removed" error whenever this mod's menu opened. The menu is back to the VIper 0.2.24 one; your keys and settings are kept (VIper 8711262f).

## v0.1.4

- Built on VIper framework 9d713180: menu text that is too long now shrinks, then ends in "…".
- New default keys, plain number-pad keys: Next in Category **Num +** (was Alt+PageDown),
  Previous in Category **Num -** (was Alt+PageUp). With Keyboard and Mouse Settings, Alt also
  switched shoulders. The menu's own key, used only when the launcher gives it none, is **F6**
  (was Ctrl+F7). This mod never wrote its keys into the settings file, so a key there is one you
  set yourself and stays. The menu shows the keys you actually have.

## v0.1.3

- Menu text fits on screen: the title is "Weapon Switcher" (the weapon in your hand is in the
  row descriptions), and the rows are "Next in Category", "Previous in Category" and
  "Multiple Weapons per Slot".

## v0.1.2

- The Loadout Switcher menu's own key is now Ctrl+F7 (was F10). The launcher gives each mod's
  menu a free F5-F12 key, but only while one is left; past that a menu falls back to the key
  built into the mod, and F10 is built into Aircraft Tools and six other mods, so their menus
  opened together. A menu key the launcher assigned, or one you set yourself, is kept.
- The "hold a weapon first" hint names the menu key you actually have.

## v0.1.1

- New default keys for cycling: Alt+PageDown (next) and Alt+PageUp (previous), was PageDown /
  PageUp, which the Manual Transmission mod uses to shift gears. Keys you set yourself are kept
  (the action names `next_weapon_in_category` / `prev_weapon_in_category` are unchanged). The menu
  shows the keys you actually have bound.

## v0.1.0

- Repository created from the VIper monorepo (`mods/examples/weapon-cycle`). Same behaviour as the
  store's v0.1.0.
