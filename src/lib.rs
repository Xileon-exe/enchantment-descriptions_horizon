//! Enchantment Descriptions, ported from the Fabric mod of the same name (Darkhax, LGPL 2.1).
//!
//! The original mixes into `ItemEnchantments.addToTooltip` and appends a description line right
//! after each enchantment line, and into `ItemStack.getTooltipLines` to add the "hold shift"
//! notice. Horizon hands a mod the finished tooltip through `item_tooltip`, so this mod matches
//! each enchantment's own line there and inserts its description after it, in the same order, with
//! the same lookups, the same config and the same wording.

mod config;
mod json;
mod logic;

use config::{Config, DEFAULT_TEXT};
use logic::{
    Description, base_key, component_enchantments, description_key, insert_descriptions,
    line_names, show_activation, with_activation_notice,
};
use mod_api::{
    ClientHost, Config as ApiConfig, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent, Hooks,
    HostSide, ItemTooltipEvent, RegisterConfigsEvent, Registrar, RegistrationContext,
    ScreenInitPostEvent, ScreenOpening, ScreenOpeningEvent, SettingSpec, Text,
};
use std::sync::{Mutex, OnceLock, RwLock};

/// The mod's id: its config folder and its settings namespace.
const MOD_ID: &str = "ench_desc";

/// The mod's page in Options > Mods: two switches, the game keeps their values and applies them
/// at once. `display_activate_text` is the same key as the config file's, one option with one
/// name: the line that asks for Shift.
const ENABLED_SETTING: &str = "enabled";
const ENABLED_LABEL: &str = "enchdesc.setting.enabled";
const ENABLED_TOOLTIP: &str = "enchdesc.setting.enabled.tooltip";
const DISPLAY_SETTING: &str = "display_activate_text";
const DISPLAY_LABEL: &str = "enchdesc.setting.display_activate_text";
const DISPLAY_TOOLTIP: &str = "enchdesc.setting.display_activate_text.tooltip";

/// The enchanting table's menu type, for `only_in_enchanting_table`.
const ENCHANTING_MENU: &str = "minecraft:enchantment";

/// The settings, kept where every hook can read them.
fn settings() -> &'static RwLock<Config> {
    static SETTINGS: OnceLock<RwLock<Config>> = OnceLock::new();
    SETTINGS.get_or_init(|| RwLock::new(Config::default()))
}

fn current() -> Config {
    settings()
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

fn store(text: &str) {
    let parsed = config::parse(text);
    *settings()
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = parsed;
}

/// The menu type of the screen that opened last, for `only_in_enchanting_table`.
fn screen_menu() -> &'static Mutex<Option<String>> {
    static MENU: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    MENU.get_or_init(|| Mutex::new(None))
}

fn remember_screen(menu: Option<&str>) {
    *screen_menu()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = menu.map(str::to_owned);
}

/// Whether the enchanting table's screen is the one open.
fn in_enchanting_table(host: &dyn ClientHost) -> bool {
    if host.observed_screen_id().is_none() {
        return false;
    }
    screen_menu()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_deref()
        == Some(ENCHANTING_MENU)
}

/// Logs a missing description once per key, as the original does.
fn warn_missing(base: &str) {
    static SEEN: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    let seen = SEEN.get_or_init(|| Mutex::new(Vec::new()));
    let mut seen = seen
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if seen.len() >= 1024 || seen.iter().any(|key| key == base) {
        return;
    }
    seen.push(base.to_owned());
    log::warn!("Enchantment {base} does not have a description!");
}

/// The enchantments of a stack, both the ones it carries and an enchanted book's stored ones,
/// and whether they are the stored ones (what only an enchanted book carries).
fn stack_enchantments(stack: &mod_api::ItemStack) -> (Vec<(String, u32)>, bool) {
    stack.components().map_or_else(
        || (Vec::new(), false),
        |components| component_enchantments(components.as_nbt()),
    )
}

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// The mod's page in Options > Mods. Both toggles start on, as their config keys do, and the
    /// game applies a change on the next tooltip: no reload, no restart.
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let _ = registrar.register_setting(
            SettingSpec::toggle(ENABLED_SETTING, ENABLED_LABEL, true).tooltip(ENABLED_TOOLTIP),
        );
        let _ = registrar.register_setting(
            SettingSpec::toggle(DISPLAY_SETTING, DISPLAY_LABEL, true).tooltip(DISPLAY_TOOLTIP),
        );
    }

    /// `config/ench_desc.json`, the file the original's Prickle config writes.
    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event
            .configs
            .push(ApiConfig::new(MOD_ID, ConfigKind::Client, DEFAULT_TEXT).file("ench_desc.json"));
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        if event.config.mod_id == MOD_ID {
            store(&event.config.text);
        }
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        if event.config.mod_id == MOD_ID {
            store(&event.config.text);
        }
    }

    /// Remembers the menu of the screen that opens, so `only_in_enchanting_table` can tell the
    /// enchanting table from another container screen (every container draws on the inventory
    /// screen in Horizon).
    fn screen_opening(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        remember_screen(event.new.menu);
        None
    }

    /// The current screen's menu, once it is observed: a container's menu type arrives with the
    /// screen, and this keeps the check right when the screen opened before its menu was known.
    fn screen_init_post(&self, _host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        remember_screen(event.screen.menu);
    }

    /// `ItemTooltipEvent`: the whole tooltip, once its component lines are in place.
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        // Two off switches, and either one wins: the toggle in Options > Mods, applied on the next
        // tooltip, and `enabled` in the config file.
        let config = current();
        if !config.enabled || host.setting_bool(ENABLED_SETTING) == Some(false) {
            return;
        }
        if event.lines.is_empty() {
            return;
        }
        let (enchantments, stored) = stack_enchantments(event.stack);
        if enchantments.is_empty() {
            return;
        }
        // `canDisplayDescription`: the two filters of the original. An enchanted book's own
        // enchantments are its `stored_enchantments`, an item no other stack carries.
        if config.only_on_books && !stored {
            return;
        }
        if config.only_in_enchanting_table && !in_enchanting_table(host) {
            return;
        }
        // `isKeybindConditionMet`: shift, when the config asks for it. The notice that asks for
        // it has its own switch, on the mod's page and in the config file, either one off hiding
        // the line; the descriptions wait for shift either way.
        if config.require_keybind && !host.modifiers().shift() {
            let show = show_activation(
                config.display_activate_text,
                host.setting_bool(DISPLAY_SETTING),
            );
            *event.lines =
                with_activation_notice(std::mem::take(event.lines), show, &config.activate_text);
            return;
        }
        let levels: Vec<(String, u32)> = host
            .enchantments()
            .into_iter()
            .map(|info| (info.id, info.max_level))
            .collect();
        let mut descriptions = Vec::with_capacity(enchantments.len());
        for (id, level) in &enchantments {
            let base = base_key(id);
            let Some(key) = description_key(&base, *level, |key| host.translate(key).is_some())
            else {
                warn_missing(&base);
                continue;
            };
            let max_level = levels
                .iter()
                .find(|(known, _)| known == id)
                .map_or(*level, |(_, max)| *max);
            let candidates = line_names(id, *level, max_level, |key| host.translate(key));
            let mut line = config.prefix.clone();
            line = line.append(config::styled(
                Text::translate(key, Vec::new()),
                &config.style,
            ));
            line = line.append(config.suffix.clone());
            descriptions.push(Description {
                candidates,
                text: line,
            });
        }
        if descriptions.is_empty() {
            return;
        }
        let plain: Vec<String> = event
            .lines
            .iter()
            .map(|(text, _)| host.text_string(text).unwrap_or_default())
            .collect();
        *event.lines = insert_descriptions(std::mem::take(event.lines), &plain, &descriptions);
    }
}
