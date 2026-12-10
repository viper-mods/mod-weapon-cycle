//! Weapon Loadout Switcher (`weapon-cycle` v0.1.0): cycle between all owned weapons of the same
//! type (e.g. multiple Pistols, Rifles, Shotguns, SMGs, Snipers, Melee, Throwables) without
//! dropping your current weapon.
//!
//! Default keys (all rebindable in VIper's Key Bindings tab or `mods/viper_weapon_cycle.toml`):
//! - **NumpadAdd** (Num +): Next owned weapon in current weapon category
//! - **NumpadSubtract** (Num -): Previous owned weapon in current weapon category
//! - **F6** (`menu`): Open the Owned Loadout Switcher menu (grouped by weapon type). The launcher
//!   gives the menu a free key; F6 applies only when it has none.
//!
//! Defaults are plain keys: Keyboard and Mouse Settings binds Ctrl (dive), Shift (sprint) and Alt
//! (switch shoulder), so a chord also pressed a game action. PageUp / PageDown shift gears in the
//! Manual Transmission mod.

#![no_std]

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::RefCell;

use viper::menu::{Event, Menu, MenuHandler, Page, Row};
use viper::{Chord, Game, Key, Mod, Result, Weapon, WeaponModel};

viper::register!(register);

const PAGE_MAIN: u32 = 0;
const PAGE_GROUP: u32 = 1;

const ROW_NEXT: usize = 0;
const ROW_PREV: usize = 1;
const ROW_MULTI_SLOT: usize = 2;
const ROW_GROUPS_START: usize = 3;

struct State {
    catalog: Vec<WeaponModel>,
    allow_multi_slot: bool,
    /// Currently open category list in the menu.
    open_groups: Vec<String>,
    open_group_weapons: Vec<WeaponModel>,
    /// The cycle keys as bound, for the menu.
    next_key: String,
    prev_key: String,
    menu_key: String,
}

/// Number-pad + / - (Alt+PageDown / Alt+PageUp in 0.1.1-0.1.3, PageDown / PageUp before).
const NEXT_KEY: &str = "NumpadAdd";
const PREV_KEY: &str = "NumpadSubtract";
/// The menu key when the launcher gives none (Ctrl+F7 in 0.1.2-0.1.3, F10 before): a plain key.
const MENU_KEY: &str = "F6";

/// A `[keys]` entry as text for the player: the default when unset, "no key" when unbound, else
/// its first key.
fn key_label(raw: Option<&str>, default: &str) -> String {
    let v = raw.map(str::trim).unwrap_or(default);
    let first = v.split(',').next().unwrap_or("").trim();
    if first.is_empty() || first.eq_ignore_ascii_case("none") {
        return String::from("no key");
    }
    // The number pad as the player reads it: `Num +` for `NumpadAdd`, `Num 7` for `Numpad7`.
    let lower = first.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("numpad").or_else(|| lower.strip_prefix("num")) {
        let sym = match rest {
            "divide" | "slash" => "/",
            "multiply" | "star" => "*",
            "subtract" | "minus" => "-",
            "add" | "plus" => "+",
            "decimal" | "dot" => ".",
            d if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() => d,
            _ => return first.to_string(),
        };
        return format!("Num {sym}");
    }
    first.to_string()
}

impl State {
    fn new() -> Self {
        Self {
            catalog: Vec::new(),
            allow_multi_slot: true,
            open_groups: Vec::new(),
            open_group_weapons: Vec::new(),
            next_key: key_label(None, NEXT_KEY),
            prev_key: key_label(None, PREV_KEY),
            menu_key: String::from(MENU_KEY),
        }
    }

    fn ensure_catalog(&mut self, g: &Game<'_>) {
        if self.catalog.is_empty() {
            self.catalog = g.weapons();
        }
    }

    fn group_of(w: &WeaponModel) -> &str {
        if w.group.is_empty() {
            "Other"
        } else {
            &w.group
        }
    }

    /// Returns all weapons from the catalog that the player currently owns, grouped by category.
    fn owned_by_group(&mut self, g: &Game<'_>) -> BTreeMap<String, Vec<WeaponModel>> {
        self.ensure_catalog(g);
        let mut by_group: BTreeMap<String, Vec<WeaponModel>> = BTreeMap::new();
        let Ok(me) = g.player() else {
            return by_group;
        };
        for w in &self.catalog {
            if me.has_weapon(w.weapon).unwrap_or(false) {
                let grp = Self::group_of(w).to_string();
                by_group.entry(grp).or_default().push(w.clone());
            }
        }
        by_group
    }

    fn find_model(&self, weapon: Weapon) -> Option<&WeaponModel> {
        self.catalog.iter().find(|w| w.weapon == weapon)
    }
}

/// Cycles forward (`dir > 0`) or backward (`dir < 0`) through all owned weapons in the same
/// category as the currently held weapon.
fn cycle_current_category(g: &Game<'_>, st: &mut State, dir: i32) -> Result<()> {
    st.ensure_catalog(g);
    let me = g.player()?;
    let Some(cur) = me.weapon_in_hand()? else {
        let _ = g.notify(&format!("Hold a weapon first (or press {} for Loadout Switcher)", st.menu_key));
        return Ok(());
    };
    let group_name = st
        .find_model(cur)
        .map(|w| State::group_of(w).to_string())
        .unwrap_or_else(|| String::from("Other"));

    let owned: Vec<WeaponModel> = st
        .catalog
        .iter()
        .filter(|w| State::group_of(w) == group_name && me.has_weapon(w.weapon).unwrap_or(false))
        .cloned()
        .collect();

    if owned.len() <= 1 {
        let _ = g.notify(&format!("Only 1 owned weapon in {group_name}"));
        return Ok(());
    }

    let cur_idx = owned.iter().position(|w| w.weapon == cur).unwrap_or(0);
    let len = owned.len() as isize;
    let next_idx = ((cur_idx as isize + dir as isize).rem_euclid(len)) as usize;
    let next = &owned[next_idx];
    me.select_weapon(next.weapon)?;
    let _ = g.notify(&format!(
        "{group_name} [{}/{}]: {}",
        next_idx + 1,
        owned.len(),
        next.label()
    ));
    Ok(())
}

struct LoadoutMenu {
    state: Rc<RefCell<State>>,
}

impl LoadoutMenu {
    fn build_main(&self, g: &Game<'_>) -> Page {
        let mut st = self.state.borrow_mut();
        let by_group = st.owned_by_group(g);
        let cur_held = g
            .player()
            .ok()
            .and_then(|p| p.weapon_in_hand().ok().flatten())
            .and_then(|w| st.find_model(w).map(|m| m.label()))
            .unwrap_or_else(|| String::from("Unarmed"));

        let mut rows: Vec<Row> = Vec::new();
        rows.push(
            Row::action("Next in Category")
                .detail(st.next_key.clone())
                .description(format!("Cycles to the next owned weapon of the type you hold (now: {cur_held})")),
        );
        rows.push(
            Row::action("Previous in Category")
                .detail(st.prev_key.clone())
                .description(format!("Cycles to the previous owned weapon of the type you hold (now: {cur_held})")),
        );
        rows.push(
            Row::toggle("Multiple Weapons per Slot", st.allow_multi_slot)
                .description("Disables GTA VI's 1-weapon-per-slot cap so you can carry multiple pistols/rifles"),
        );

        st.open_groups.clear();
        for (grp, list) in &by_group {
            st.open_groups.push(grp.clone());
            rows.push(
                Row::submenu(format!("{grp} ({})", list.len()))
                    .description("Browse and equip any owned weapon in this category without dropping"),
            );
        }
        if st.open_groups.is_empty() {
            rows.push(
                Row::action("No weapons in inventory")
                    .description("Pick up or spawn weapons first"),
            );
        }

        // Titles show about 18 characters, rows about 28: the held weapon is in the descriptions.
        Page::new(PAGE_MAIN, "Weapon Switcher", rows)
    }

    fn build_group(&self, g: &Game<'_>, grp_name: &str) -> Page {
        let mut st = self.state.borrow_mut();
        let by_group = st.owned_by_group(g);
        let cur = g.player().ok().and_then(|p| p.weapon_in_hand().ok().flatten());
        let list = by_group.get(grp_name).cloned().unwrap_or_default();
        st.open_group_weapons = list.clone();

        let rows: Vec<Row> = list
            .iter()
            .map(|w| {
                let detail = if cur == Some(w.weapon) { "equipped" } else { "" };
                Row::action(w.label())
                    .detail(detail)
                    .description("Equip this weapon without dropping your current one")
            })
            .collect();

        Page::new(PAGE_GROUP, format!("{grp_name} ({})", list.len()), rows)
    }
}

impl MenuHandler for LoadoutMenu {
    fn open(&mut self, g: &Game<'_>) -> Result<Page> {
        Ok(self.build_main(g))
    }

    fn event(&mut self, g: &Game<'_>, menu: &mut Menu, event: Event) -> Result<()> {
        match event {
            Event::Selected {
                page: PAGE_MAIN,
                row: ROW_NEXT,
            } => {
                let mut st = self.state.borrow_mut();
                let _ = cycle_current_category(g, &mut st, 1);
            }
            Event::Selected {
                page: PAGE_MAIN,
                row: ROW_PREV,
            } => {
                let mut st = self.state.borrow_mut();
                let _ = cycle_current_category(g, &mut st, -1);
            }
            Event::Toggled {
                page: PAGE_MAIN,
                row: ROW_MULTI_SLOT,
                on,
            } => {
                {
                    let mut st = self.state.borrow_mut();
                    st.allow_multi_slot = on;
                }
                if let Ok(me) = g.player() {
                    let _ = me.set_weapon_slot_limit(!on);
                }
                let _ = g.store().set("weapon_cycle.allow_multi_slot", on);
                let _ = g.notify(if on {
                    "Multiple weapons per slot: ON"
                } else {
                    "Multiple weapons per slot: OFF (vanilla limit)"
                });
            }
            Event::Selected {
                page: PAGE_MAIN,
                row,
            } if row >= ROW_GROUPS_START => {
                let grp_opt = self
                    .state
                    .borrow()
                    .open_groups
                    .get(row - ROW_GROUPS_START)
                    .cloned();
                if let Some(grp) = grp_opt {
                    menu.push(self.build_group(g, &grp));
                }
            }
            Event::Selected {
                page: PAGE_GROUP,
                row,
            } => {
                let w_opt = self.state.borrow().open_group_weapons.get(row).cloned();
                if let Some(w) = w_opt {
                    if let Ok(me) = g.player() {
                        let _ = me.select_weapon(w.weapon);
                        let _ = g.notify(&format!("Equipped: {}", w.label()));
                    }
                    // Refresh equipped badge
                    let grp = State::group_of(&w).to_string();
                    let refreshed = self.build_group(g, &grp);
                    if let Some(p) = menu.page_mut() {
                        p.set_rows(refreshed.rows);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}

fn register(m: &mut Mod) {
    let state = Rc::new(RefCell::new(State::new()));
    {
        let mut st = state.borrow_mut();
        st.next_key = key_label(m.key_setting("next_weapon_in_category"), NEXT_KEY);
        st.prev_key = key_label(m.key_setting("prev_weapon_in_category"), PREV_KEY);
        st.menu_key = key_label(m.key_setting("menu"), MENU_KEY);
    }

    let s_start = Rc::clone(&state);
    m.on_start(move |g| {
        let allow = g.store().get_bool("weapon_cycle.allow_multi_slot").unwrap_or(true);
        s_start.borrow_mut().allow_multi_slot = allow;
        if allow {
            if let Ok(me) = g.player() {
                let _ = me.set_weapon_slot_limit(false);
            }
        }
        Ok(())
    });

    let s_next = Rc::clone(&state);
    m.action("next_weapon_in_category", Chord::new(Key::NumpadAdd), move |g| {
        cycle_current_category(g, &mut s_next.borrow_mut(), 1)
    });

    let s_prev = Rc::clone(&state);
    m.action("prev_weapon_in_category", Chord::new(Key::NumpadSubtract), move |g| {
        cycle_current_category(g, &mut s_prev.borrow_mut(), -1)
    });

    let s_menu = Rc::clone(&state);
    m.menu(Key::F6, LoadoutMenu { state: s_menu });
}

#[cfg(test)]
mod tests {
    use super::*;
    use viper::Binding;

    #[test]
    fn defaults_are_plain_keys_and_read_well() {
        for (k, want) in [(NEXT_KEY, "Num +"), (PREV_KEY, "Num -"), (MENU_KEY, "F6")] {
            let c: Chord = k.parse().unwrap();
            assert!(!c.ctrl && !c.shift && !c.alt, "{k} is a chord");
            assert_eq!(key_label(None, k), want);
        }
        assert_eq!(key_label(Some("Alt+PageDown"), NEXT_KEY), "Alt+PageDown", "a chosen key is shown");
        assert_eq!(key_label(Some("none"), NEXT_KEY), "no key");
        let _ = Binding::from(Key::F6);
    }
}
