//! Enchantment Descriptions, ported from the Fabric mod of the same name (Darkhax, LGPL 2.1).
//!
//! The original mixes into `ItemEnchantments.addToTooltip` and appends a description line right
//! after each enchantment line. Horizon hands a mod the finished tooltip through `item_tooltip`,
//! so this mod matches each enchantment's own line there and inserts its description after it, in
//! the same order, with the same lookups, the same config and the same wording.

mod config;
mod json;
mod logic;

use config::{Config, DEFAULT_TEXT};
use logic::{
    Description, base_key, component_enchantments, description_key, insert_descriptions, line_names,
};
use mod_api::{
    ClientHost, Config as ApiConfig, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent, Hooks,
    HostSide, ItemTooltipEvent, RegisterConfigsEvent, Registrar, RegistrationContext,
    ScreenInitPostEvent, ScreenOpening, ScreenOpeningEvent, SettingSpec, Text,
};
use std::sync::{Mutex, OnceLock, RwLock};

/// The mod's id: its config folder and its settings namespace.
const MOD_ID: &str = "ench_desc";

/// The mod's page in Options > Mods: one switch, the game keeps its value and applies it at once.
const ENABLED_SETTING: &str = "enabled";
const ENABLED_LABEL: &str = "enchdesc.setting.enabled";
const ENABLED_TOOLTIP: &str = "enchdesc.setting.enabled.tooltip";

/// The enchanting table's menu type, for `only_in_enchanting_table`.
const ENCHANTING_MENU: &str = "minecraft:enchantment";

/// `Items.ENCHANTED_BOOK`, the one item `only_on_books` accepts.
const ENCHANTED_BOOK: &str = "minecraft:enchanted_book";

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

/// Parses the config file into the live settings. A file the reader refuses keeps the defaults,
/// as the original keeps its own when Gson refuses the file, and says so in the log: a silent
/// fallback makes a broken edit impossible to diagnose.
fn store(text: &str) {
    let parsed = match config::parse(text) {
        Ok(parsed) => parsed,
        Err(error) => {
            log::warn!(
                "ench_desc: config/ench_desc.json does not parse ({error}); keeping the defaults"
            );
            Config::default()
        }
    };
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

/// Logs `message` once per key, up to 1024 keys, as the original logs each missing description
/// once. A wasm mod writes to the game log through the `log` crate; a tooltip is shown every frame
/// the cursor rests, so the cap is what keeps a broken enchantment from flooding it.
fn warn_once(key: &str, message: impl FnOnce() -> String) {
    static SEEN: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    let seen = SEEN.get_or_init(|| Mutex::new(Vec::new()));
    let mut seen = seen
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if seen.len() >= 1024 || seen.iter().any(|seen| seen == key) {
        return;
    }
    seen.push(key.to_owned());
    log::warn!("{}", message());
}

/// Logs a missing description once per key, with the original's wording.
fn warn_missing(base: &str) {
    warn_once(base, || {
        format!("Enchantment {base} does not have a description!")
    });
}

/// The enchantments of a stack: the ones it carries and an enchanted book's stored ones.
fn stack_enchantments(stack: &mod_api::ItemStack) -> Vec<(String, u32)> {
    stack.components().map_or_else(Vec::new, |components| {
        component_enchantments(components.as_nbt())
    })
}

/// Whether the stack is an enchanted book, as `canDisplayDescription` asks with
/// `Items.ENCHANTED_BOOK`: the stack's own item key against the registry's key for the book, not
/// a component some other item might carry.
///
/// The API's id read for an item key (`item_key_id`) is on the area backend, which the API marks
/// hidden for mods; resolving the one id this mod cares about gives the same comparison through
/// the documented handle call.
fn is_enchanted_book(host: &dyn ClientHost, stack: &mod_api::ItemStack) -> bool {
    mod_api::Identifier::parse(ENCHANTED_BOOK)
        .ok()
        .and_then(|id| host.item_key(&id))
        .is_some_and(|key| key == stack.item())
}

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// The mod's page in Options > Mods. The switch starts on, as its config key does, and the
    /// game applies a change on the next tooltip: no reload, no restart.
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        // The switch starts at `enabled`'s value, not at a literal: a file that says `false` is
        // meant to show off here too.
        let _ = registrar.register_setting(
            SettingSpec::toggle(ENABLED_SETTING, ENABLED_LABEL, current().enabled)
                .tooltip(ENABLED_TOOLTIP),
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
        let enchantments = stack_enchantments(event.stack);
        if enchantments.is_empty() {
            return;
        }
        // `canDisplayDescription`: the two filters of the original.
        if config.only_on_books && !is_enchanted_book(host, event.stack) {
            return;
        }
        if config.only_in_enchanting_table && !in_enchanting_table(host) {
            return;
        }
        // `isKeybindConditionMet`: the original's Shift option, dropped. Horizon's `item_tooltip`
        // is handed a finished tooltip with no key state the game acts on, so the option changed
        // nothing in game; the descriptions always show.
        let levels: Vec<(String, u32)> = host
            .enchantments()
            .into_iter()
            .map(|info| (info.id, info.max_level))
            .collect();
        let mut descriptions = Vec::with_capacity(enchantments.len());
        let mut described = Vec::with_capacity(enchantments.len());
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
            described.push(id.clone());
        }
        if descriptions.is_empty() {
            return;
        }
        let plain: Vec<String> = event
            .lines
            .iter()
            .map(|(text, _)| host.text_string(text).unwrap_or_default())
            .collect();
        // A description lands only on a line that reads its own name. When no line does, the
        // enchantment is named something this port cannot predict (a custom `description`
        // component key, the gap behind row 12), and a log line is what makes that diagnosable
        // instead of a tooltip quietly missing one.
        for (id, description) in described.iter().zip(&descriptions) {
            if !description
                .candidates
                .iter()
                .any(|name| plain.iter().any(|line| line == name))
            {
                warn_once(id, || {
                    format!(
                        "ench_desc: no tooltip line reads {id} ({}); its description is not placed",
                        description.candidates.join(" / ")
                    )
                });
            }
        }
        *event.lines = insert_descriptions(std::mem::take(event.lines), &plain, &descriptions);
    }
}
