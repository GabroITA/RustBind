use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use directories::BaseDirs;

use crate::config::error::ConfigError;
use crate::config::schema::Config;
use crate::core::action::InputAction;
use crate::core::{
    CURRENT_SCHEMA_VERSION, MAX_ACTIONS_PER_SEQUENCE, MAX_AUTO_SUSPEND_IDLE_SECONDS, MAX_DELAY_MS,
    MAX_EVENTS_PER_SECOND, MAX_EXCLUDED_PROCESSES, MAX_GROUPS_PER_CONFIG, MAX_MOUSE_MOVE_DELTA,
    MAX_MOUSE_SCROLL_STEPS, MAX_RULE_DURATION_BUDGET_MS, MAX_RULE_EVENTS_BUDGET,
    MAX_RULE_TOTAL_DELAY_BUDGET_MS, MAX_RULES_PER_CONFIG, MAX_SEND_TEXT_LENGTH,
    MAX_WINDOW_FILTER_LEN, MIN_DELAY_MS, MIN_EVENTS_PER_SECOND,
};

static TMP_FILE_COUNTER: AtomicUsize = AtomicUsize::new(1);

/// Gestore responsabile di caricamento, salvataggio, backup e validazione della configurazione.
pub struct ConfigManager;

impl ConfigManager {
    /// Risolve la directory dati utente (`%APPDATA%\RustBind`).
    pub fn resolve_app_data_dir(base_config_dir: &Path) -> PathBuf {
        base_config_dir.join("RustBind")
    }

    /// Determina la directory dati standard (`%APPDATA%\RustBind`).
    pub fn default_app_data_dir() -> Result<PathBuf, ConfigError> {
        let base_dirs = BaseDirs::new().ok_or(ConfigError::AppDataNotFound)?;
        Ok(Self::resolve_app_data_dir(base_dirs.config_dir()))
    }

    /// Risolve la directory unica dei file di configurazione (`%APPDATA%\RustBind\configs`).
    pub fn resolve_profiles_dir(base_config_dir: &Path) -> PathBuf {
        Self::resolve_app_data_dir(base_config_dir).join("configs")
    }

    /// Determina la directory standard dei file di configurazione (`%APPDATA%\RustBind\configs`).
    pub fn default_profiles_dir() -> Result<PathBuf, ConfigError> {
        let base_dirs = BaseDirs::new().ok_or(ConfigError::AppDataNotFound)?;
        Ok(Self::resolve_profiles_dir(base_dirs.config_dir()))
    }

    /// Risolve il percorso predefinito del file principale (`%APPDATA%\RustBind\configs\config.toml`).
    ///
    /// Funzione pura per testare la risoluzione deterministica senza dipendere dall'ambiente di sistema.
    pub fn resolve_config_path(base_config_dir: &Path) -> PathBuf {
        Self::resolve_profiles_dir(base_config_dir).join("config.toml")
    }

    /// Determina il percorso standard del file predefinito (`%APPDATA%\RustBind\configs\config.toml`).
    pub fn default_config_path() -> Result<PathBuf, ConfigError> {
        let base_dirs = BaseDirs::new().ok_or(ConfigError::AppDataNotFound)?;
        Ok(Self::resolve_config_path(base_dirs.config_dir()))
    }

    /// Risolve il file marker che memorizza il nome del profilo attivo (`%APPDATA%\RustBind\.active_config`).
    pub fn resolve_active_profile_marker(base_config_dir: &Path) -> PathBuf {
        Self::resolve_app_data_dir(base_config_dir).join(".active_config")
    }

    /// Determina il percorso standard del marker profilo attivo (`%APPDATA%\RustBind\.active_config`).
    pub fn default_active_profile_marker() -> Result<PathBuf, ConfigError> {
        let base_dirs = BaseDirs::new().ok_or(ConfigError::AppDataNotFound)?;
        Ok(Self::resolve_active_profile_marker(base_dirs.config_dir()))
    }

    /// Risolve il percorso del file `.toml` attualmente attivo dentro `%APPDATA%\RustBind\configs\`.
    pub fn resolve_active_config_path(base_config_dir: &Path) -> PathBuf {
        let profiles_dir = Self::resolve_profiles_dir(base_config_dir);
        let marker = Self::resolve_active_profile_marker(base_config_dir);
        let active_name = fs::read_to_string(marker)
            .ok()
            .and_then(|raw| Self::sanitize_profile_filename(&raw).ok())
            .unwrap_or_else(|| "config.toml".to_string());
        profiles_dir.join(active_name)
    }

    /// Determina il percorso del file `.toml` attivo corrente per daemon e UI.
    pub fn default_active_config_path() -> Result<PathBuf, ConfigError> {
        let base_dirs = BaseDirs::new().ok_or(ConfigError::AppDataNotFound)?;
        Ok(Self::resolve_active_config_path(base_dirs.config_dir()))
    }

    /// Normalizza un nome file per profilo assicurando estensione `.toml` e soli caratteri sicuri.
    pub fn sanitize_profile_filename(raw_name: &str) -> Result<String, ConfigError> {
        let stem_raw = Path::new(raw_name.trim())
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .trim();
        let stem = stem_raw.strip_suffix(".toml").unwrap_or(stem_raw);
        let cleaned: String = stem
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let trimmed = cleaned.trim_matches('_');
        if trimmed.is_empty() {
            return Err(ConfigError::InvalidPath(PathBuf::from(raw_name)));
        }
        Ok(format!("{}.toml", trimmed))
    }

    /// Valida rigorosamente la struttura della configurazione e tutti i vincoli di sicurezza applicativi.
    pub fn validate(config: &Config) -> Result<(), ConfigError> {
        // 1. Validazione rigorosa della versione dello schema
        if config.schema_version != CURRENT_SCHEMA_VERSION {
            return Err(ConfigError::UnsupportedSchemaVersion {
                expected: CURRENT_SCHEMA_VERSION,
                found: config.schema_version,
            });
        }

        // 2. Validazione rate limit globale e hotkey di sistema
        if config.settings.max_events_per_second < MIN_EVENTS_PER_SECOND
            || config.settings.max_events_per_second > MAX_EVENTS_PER_SECOND
        {
            return Err(ConfigError::InvalidRateLimit {
                min: MIN_EVENTS_PER_SECOND,
                max: MAX_EVENTS_PER_SECOND,
            });
        }
        if config.settings.resume_hotkey == Some(config.settings.kill_switch) {
            return Err(ConfigError::ResumeHotkeyConflictsWithKillSwitch);
        }
        if config.rules.len() > MAX_RULES_PER_CONFIG {
            return Err(ConfigError::TooManyRules {
                count: config.rules.len(),
                max: MAX_RULES_PER_CONFIG,
            });
        }
        if config.groups.len() > MAX_GROUPS_PER_CONFIG {
            return Err(ConfigError::TooManyGroups {
                count: config.groups.len(),
                max: MAX_GROUPS_PER_CONFIG,
            });
        }
        if config.settings.active_groups.len() > MAX_GROUPS_PER_CONFIG {
            return Err(ConfigError::TooManyGroups {
                count: config.settings.active_groups.len(),
                max: MAX_GROUPS_PER_CONFIG,
            });
        }
        if let Some(idle_seconds) = config.settings.auto_suspend_idle_seconds
            && (idle_seconds == 0 || idle_seconds > MAX_AUTO_SUSPEND_IDLE_SECONDS)
        {
            return Err(ConfigError::InvalidAutoSuspendIdle {
                max: MAX_AUTO_SUSPEND_IDLE_SECONDS,
            });
        }
        if config.settings.excluded_processes.len() > MAX_EXCLUDED_PROCESSES {
            return Err(ConfigError::TooManyExcludedProcesses {
                count: config.settings.excluded_processes.len(),
                max: MAX_EXCLUDED_PROCESSES,
            });
        }
        for raw in &config.settings.excluded_processes {
            if raw.trim().is_empty() {
                return Err(ConfigError::EmptyWindowFilter);
            }
            if raw.chars().count() > MAX_WINDOW_FILTER_LEN {
                return Err(ConfigError::WindowFilterTooLong {
                    max: MAX_WINDOW_FILTER_LEN,
                });
            }
            if raw.contains('\\') || raw.contains('/') || raw.contains('\0') {
                return Err(ConfigError::InvalidProcessNameFilter);
            }
            if raw
                .split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .count()
                == 0
            {
                return Err(ConfigError::EmptyWindowFilter);
            }
        }
        let mut seen_compat_groups: HashSet<String> = HashSet::new();
        if config.settings.compatibility_groups.len() > MAX_GROUPS_PER_CONFIG {
            return Err(ConfigError::TooManyGroups {
                count: config.settings.compatibility_groups.len(),
                max: MAX_GROUPS_PER_CONFIG,
            });
        }
        for group in &config.settings.compatibility_groups {
            let trimmed = group.trim();
            if !is_valid_ascii_identifier(trimmed) {
                return Err(ConfigError::InvalidRuleGroup);
            }
            if !seen_compat_groups.insert(trimmed.to_string()) {
                return Err(ConfigError::DuplicateCompatibilityGroup(
                    trimmed.to_string(),
                ));
            }
        }
        let mut declared_groups: HashSet<String> = HashSet::new();
        for group in &config.groups {
            let trimmed = group.trim();
            if !is_valid_ascii_identifier(trimmed) {
                return Err(ConfigError::InvalidRuleGroup);
            }
            if !declared_groups.insert(trimmed.to_string()) {
                return Err(ConfigError::DuplicateRuleGroup(trimmed.to_string()));
            }
        }
        for (group, wf) in &config.group_filters {
            let trimmed = group.trim();
            if trimmed == crate::core::rule::default_rule_group()
                || !is_valid_ascii_identifier(trimmed)
            {
                return Err(ConfigError::InvalidRuleGroup);
            }
            Self::validate_window_filter(wf)?;
        }
        let mut seen_active_groups: HashSet<String> = HashSet::new();
        for group in &config.settings.active_groups {
            let trimmed = group.trim();
            if !is_valid_ascii_identifier(trimmed) {
                return Err(ConfigError::InvalidRuleGroup);
            }
            if !seen_active_groups.insert(trimmed.to_string()) {
                return Err(ConfigError::DuplicateActiveGroup(trimmed.to_string()));
            }
        }

        // 3. Validazione regole
        let mut seen_ids = HashSet::new();
        let mut seen_names = HashSet::new();
        for rule in &config.rules {
            let id = rule.id.trim();
            if !is_valid_ascii_identifier(id) {
                return Err(ConfigError::InvalidRuleId);
            }

            if let Some(max_duration) = rule.max_duration_ms
                && (max_duration == 0 || max_duration > MAX_RULE_DURATION_BUDGET_MS)
            {
                return Err(ConfigError::InvalidRuleBudget {
                    rule_id: rule.id.clone(),
                    field: "max_duration_ms",
                    max: MAX_RULE_DURATION_BUDGET_MS,
                });
            }
            if let Some(max_events) = rule.max_events
                && (max_events == 0 || max_events > MAX_RULE_EVENTS_BUDGET)
            {
                return Err(ConfigError::InvalidRuleBudget {
                    rule_id: rule.id.clone(),
                    field: "max_events",
                    max: MAX_RULE_EVENTS_BUDGET as u64,
                });
            }
            if let Some(max_delay) = rule.max_total_delay_ms
                && (max_delay == 0 || max_delay > MAX_RULE_TOTAL_DELAY_BUDGET_MS)
            {
                return Err(ConfigError::InvalidRuleBudget {
                    rule_id: rule.id.clone(),
                    field: "max_total_delay_ms",
                    max: MAX_RULE_TOTAL_DELAY_BUDGET_MS,
                });
            }

            let name = rule.name.trim();
            if name.is_empty() {
                return Err(ConfigError::EmptyRuleName);
            }
            if !seen_names.insert(name.to_ascii_lowercase()) {
                return Err(ConfigError::DuplicateRuleName);
            }

            for g in &rule.groups {
                if !is_valid_ascii_identifier(g) {
                    return Err(ConfigError::InvalidRuleGroup);
                }
            }
            if rule.enabled && rule.effective_groups().is_empty() {
                return Err(ConfigError::EnabledRuleWithoutGroup);
            }

            if let Some(wf) = &rule.window_filter {
                Self::validate_window_filter(wf)?;
            }

            if !seen_ids.insert(id.to_string()) {
                return Err(ConfigError::DuplicateRuleId(rule.id.clone()));
            }

            if rule.actions.is_empty() {
                return Err(ConfigError::EmptyActionSequence(rule.id.clone()));
            }

            if rule.actions.len() > MAX_ACTIONS_PER_SEQUENCE {
                return Err(ConfigError::InvalidSequenceLength {
                    rule_id: rule.id.clone(),
                    count: rule.actions.len(),
                    max: MAX_ACTIONS_PER_SEQUENCE,
                });
            }

            for action in &rule.actions {
                match action {
                    InputAction::KeyChord { binding } => {
                        if !binding.modifiers.any() {
                            return Err(ConfigError::KeyChordRequiresModifier {
                                rule_id: rule.id.clone(),
                            });
                        }
                    }
                    InputAction::SendText { text, .. } => {
                        let len = text.chars().count();
                        if len == 0 {
                            return Err(ConfigError::EmptyText(rule.id.clone()));
                        }
                        if len > MAX_SEND_TEXT_LENGTH {
                            return Err(ConfigError::TextTooLong {
                                rule_id: rule.id.clone(),
                                len,
                                max: MAX_SEND_TEXT_LENGTH,
                            });
                        }
                    }
                    InputAction::Delay { milliseconds } => {
                        if *milliseconds < MIN_DELAY_MS || *milliseconds > MAX_DELAY_MS {
                            return Err(ConfigError::InvalidDelay {
                                rule_id: rule.id.clone(),
                                min: MIN_DELAY_MS,
                                max: MAX_DELAY_MS,
                            });
                        }
                    }
                    InputAction::MouseScroll { steps, .. } => {
                        let abs_steps = steps.unsigned_abs();
                        if abs_steps == 0 || abs_steps > MAX_MOUSE_SCROLL_STEPS as u32 {
                            return Err(ConfigError::InvalidMouseScroll {
                                rule_id: rule.id.clone(),
                                max: MAX_MOUSE_SCROLL_STEPS,
                            });
                        }
                    }
                    InputAction::MouseMove { dx, dy } | InputAction::MouseDrag { dx, dy, .. } => {
                        if (*dx == 0 && *dy == 0)
                            || dx.unsigned_abs() > MAX_MOUSE_MOVE_DELTA as u32
                            || dy.unsigned_abs() > MAX_MOUSE_MOVE_DELTA as u32
                        {
                            return Err(ConfigError::InvalidMouseMove {
                                rule_id: rule.id.clone(),
                                max: MAX_MOUSE_MOVE_DELTA,
                            });
                        }
                    }
                    InputAction::Repeat { count, .. } => {
                        if !(1..=crate::core::MAX_REPEAT_COUNT).contains(count) {
                            return Err(ConfigError::InvalidRepeatCount {
                                rule_id: rule.id.clone(),
                                min: 1,
                                max: crate::core::MAX_REPEAT_COUNT,
                                found: *count,
                            });
                        }
                    }
                    InputAction::KeyClick { .. }
                    | InputAction::KeyDown { .. }
                    | InputAction::KeyUp { .. }
                    | InputAction::ToggleKey { .. }
                    | InputAction::MouseClick { .. }
                    | InputAction::MouseDown { .. }
                    | InputAction::MouseUp { .. } => {}
                }
            }
        }

        Ok(())
    }

    /// Risolve la directory degli snapshot di configurazione (`%APPDATA%\\RustBind\\snapshots`).
    pub fn resolve_snapshots_dir(base_config_dir: &Path) -> PathBuf {
        Self::resolve_app_data_dir(base_config_dir).join("snapshots")
    }

    /// Determina la directory standard degli snapshot di configurazione.
    pub fn default_snapshots_dir() -> Result<PathBuf, ConfigError> {
        let base_dirs = BaseDirs::new().ok_or(ConfigError::AppDataNotFound)?;
        Ok(Self::resolve_snapshots_dir(base_dirs.config_dir()))
    }

    /// Determina il percorso standard della bozza di recupero (`%APPDATA%\\RustBind\\draft_recovery.toml`).
    pub fn default_recovery_draft_path() -> Result<PathBuf, ConfigError> {
        let base_dirs = BaseDirs::new().ok_or(ConfigError::AppDataNotFound)?;
        Ok(Self::resolve_app_data_dir(base_dirs.config_dir()).join("draft_recovery.toml"))
    }

    /// Crea uno snapshot validato della configurazione nella directory indicata.
    pub fn create_snapshot_at(
        snapshots_dir: &Path,
        config: &Config,
    ) -> Result<PathBuf, ConfigError> {
        let toml_str = Self::save_to_string(config)?;
        fs::create_dir_all(snapshots_dir)?;
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let counter = TMP_FILE_COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = snapshots_dir.join(format!("snapshot-{millis:013}-{counter}.toml"));
        Self::atomic_write_file(&path, toml_str.as_bytes())?;
        Ok(path)
    }

    /// Crea uno snapshot nella directory standard degli snapshot.
    pub fn create_snapshot(config: &Config) -> Result<PathBuf, ConfigError> {
        let dir = Self::default_snapshots_dir()?;
        Self::create_snapshot_at(&dir, config)
    }

    /// Elenca gli snapshot nella directory indicata, dal più recente al più vecchio.
    pub fn list_snapshots_in(snapshots_dir: &Path) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(snapshots_dir) else {
            return Vec::new();
        };
        let mut out: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| {
                path.is_file()
                    && path
                        .extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
            })
            .collect();
        out.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
        out
    }

    /// Elenca gli snapshot nella directory standard, dal più recente al più vecchio.
    pub fn list_snapshots() -> Result<Vec<PathBuf>, ConfigError> {
        Ok(Self::list_snapshots_in(&Self::default_snapshots_dir()?))
    }

    /// Ripristina e valida una configurazione da un file snapshot.
    pub fn restore_snapshot(path: &Path) -> Result<Config, ConfigError> {
        Self::load_from_file(path)
    }

    /// Scrive la bozza di recupero in modo atomico dopo averla validata.
    pub fn write_recovery_draft_at(path: &Path, config: &Config) -> Result<(), ConfigError> {
        let toml_str = Self::save_to_string(config)?;
        Self::atomic_write_file(path, toml_str.as_bytes())
    }

    /// Carica la bozza di recupero se presente e valida.
    pub fn load_recovery_draft_from(path: &Path) -> Option<Config> {
        if !path.is_file() {
            return None;
        }
        Self::load_from_file(path).ok()
    }

    /// Rimuove la bozza di recupero se presente.
    pub fn clear_recovery_draft_at(path: &Path) {
        let _ = fs::remove_file(path);
    }

    fn validate_window_filter(wf: &crate::core::rule::WindowFilter) -> Result<(), ConfigError> {
        if wf.is_empty() {
            return Err(ConfigError::EmptyWindowFilter);
        }
        if let Some(proc_name) = &wf.process_name {
            if proc_name.chars().count() > MAX_WINDOW_FILTER_LEN {
                return Err(ConfigError::WindowFilterTooLong {
                    max: MAX_WINDOW_FILTER_LEN,
                });
            }
            if proc_name.contains('\\') || proc_name.contains('/') || proc_name.contains('\0') {
                return Err(ConfigError::InvalidProcessNameFilter);
            }
        }
        for raw in [&wf.title_contains, &wf.class_name].into_iter().flatten() {
            if raw.chars().count() > MAX_WINDOW_FILTER_LEN {
                return Err(ConfigError::WindowFilterTooLong {
                    max: MAX_WINDOW_FILTER_LEN,
                });
            }
            if raw.contains('\0') || raw.split(',').all(|t| t.trim().is_empty()) {
                return Err(ConfigError::InvalidContextFilter);
            }
        }
        Ok(())
    }

    /// Deserializza, normalizza (trim e deduplica dei gruppi) e valida una stringa TOML.
    pub fn load_from_str(content: &str) -> Result<Config, ConfigError> {
        let mut config: Config = toml::from_str(content)
            .map_err(|err| ConfigError::from_toml_de_error(&err, content))?;
        if config.schema_version == 1 {
            // Migrazione schema v1 -> v2: struttura compatibile, i nuovi campi hanno default.
            let mut value: toml::Value = toml::from_str(content)
                .map_err(|err| ConfigError::from_toml_de_error(&err, content))?;
            if let Some(table) = value.as_table_mut() {
                table.insert(
                    "schema_version".to_string(),
                    toml::Value::Integer(i64::from(CURRENT_SCHEMA_VERSION)),
                );
            }
            config = value
                .try_into()
                .map_err(|err| ConfigError::from_toml_de_error(&err, content))?;
        }
        Self::normalize_group_lists(&mut config);
        Self::validate(&config)?;
        Ok(config)
    }

    fn normalize_group_lists(config: &mut Config) {
        fn normalize(list: &mut Vec<String>) {
            let mut seen = HashSet::new();
            let mut out = Vec::with_capacity(list.len());
            for raw in list.drain(..) {
                let trimmed = raw.trim();
                if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
                    out.push(trimmed.to_string());
                }
            }
            *list = out;
        }
        normalize(&mut config.groups);
        normalize(&mut config.settings.active_groups);
    }

    /// Carica e valida la configurazione da un file su disco.
    pub fn load_from_file(path: &Path) -> Result<Config, ConfigError> {
        let content = fs::read_to_string(path)?;
        Self::load_from_str(&content)
    }

    /// Serializza la configurazione in formato TOML stringa.
    pub fn save_to_string(config: &Config) -> Result<String, ConfigError> {
        Self::validate(config)?;
        let toml_str =
            toml::to_string_pretty(config).map_err(|err| ConfigError::TomlSer(err.to_string()))?;
        Ok(toml_str)
    }

    /// Scrive `bytes` su `path` in modo atomico (file temporaneo nella stessa directory,
    /// `sync_all` e rename). Crea le directory genitrici se necessario.
    pub fn atomic_write_file(path: &Path, bytes: &[u8]) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| ConfigError::InvalidPath(path.to_path_buf()))?;
        let counter = TMP_FILE_COUNTER.fetch_add(1, Ordering::SeqCst);
        let tmp_name = format!("{}.tmp.{}.{}", file_name, std::process::id(), counter);
        let tmp_path = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.join(&tmp_name))
            .unwrap_or_else(|| PathBuf::from(&tmp_name));

        let write_result = (|| -> Result<(), ConfigError> {
            let mut file = fs::File::create(&tmp_path)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp_path, path)?;
            Ok(())
        })();

        if let Err(err) = write_result {
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }
        Ok(())
    }

    /// Salva la configurazione validata su file in modo atomico.
    pub fn save_to_file(config: &Config, path: &Path) -> Result<(), ConfigError> {
        let toml_str = Self::save_to_string(config)?;
        Self::atomic_write_file(path, toml_str.as_bytes())
    }

    /// Salva la configurazione in modo atomico e sicuro rispetto a file esistenti non validi.
    ///
    /// Flusso:
    /// 1. Valida e serializza `config` tramite `Self::save_to_string(config)?`.
    /// 2. Se `path` esiste già, ne verifica la validità con `Self::load_from_file(path)`:
    ///    - se non valido e `!allow_backup_and_overwrite_invalid`, restituisce
    ///      `Err(ConfigError::RefusedOverwriteInvalidFile)` lasciando intatto il file originale;
    ///    - se non valido e `allow_backup_and_overwrite_invalid == true`, crea una copia di
    ///      backup (`Self::create_backup_copy(path)?`) prima di sovrascrivere.
    /// 3. Crea la directory genitrice se mancante e scrive in modo atomico tramite file
    ///    temporaneo (`<nome>.tmp.<pid>.<counter>`), `sync_all()` e `fs::rename` (rimuovendo il
    ///    file temporaneo in caso di errore).
    ///
    /// Restituisce `Ok(Some(backup_path))` se è stato creato un backup, `Ok(None)` altrimenti.
    pub fn save_to_file_safe(
        config: &Config,
        path: &Path,
        allow_backup_and_overwrite_invalid: bool,
    ) -> Result<Option<PathBuf>, ConfigError> {
        let toml_str = Self::save_to_string(config)?;

        let mut backup_path = None;
        if path.exists() && Self::load_from_file(path).is_err() {
            if !allow_backup_and_overwrite_invalid {
                return Err(ConfigError::RefusedOverwriteInvalidFile);
            }
            backup_path = Some(Self::create_backup_copy(path)?);
        }

        Self::atomic_write_file(path, toml_str.as_bytes())?;
        Ok(backup_path)
    }

    /// Crea una copia di sicurezza del file di configurazione senza spostarlo né modificarlo.
    ///
    /// In accordo con il principio di sicurezza *fail-closed* (Sez. 3.5), i file non validi
    /// non vengono mai rinominati o spostati automaticamente all'avvio. La copia (`.bak.<timestamp>`)
    /// viene creata lasciando intatto l'originale per permettere il ripristino o l'analisi da parte dell'utente.
    pub fn backup_corrupted_file(path: &Path) -> Result<PathBuf, ConfigError> {
        Self::create_backup_copy(path)
    }

    /// Crea una copia di sicurezza esplicita (`nome.bak.<timestamp>`) del file indicato,
    /// lasciando inalterato il file di origine.
    pub fn create_backup_copy(path: &Path) -> Result<PathBuf, ConfigError> {
        if !path.exists() {
            return Err(ConfigError::InvalidPath(path.to_path_buf()));
        }

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("config.toml");

        let backup_name = format!("{}.bak.{}", file_name, now);
        let backup_path = path
            .parent()
            .map(|p| p.join(&backup_name))
            .unwrap_or_else(|| PathBuf::from(&backup_name));

        fs::copy(path, &backup_path)?;
        Ok(backup_path)
    }

    /// Esporta in modo atomico una configurazione validata nel percorso di destinazione scelto dall'utente.
    pub fn export_to_file(config: &Config, dest_path: &Path) -> Result<(), ConfigError> {
        let toml_str = Self::save_to_string(config)?;
        Self::atomic_write_file(dest_path, toml_str.as_bytes())
    }
}

/// Verifica che un identificatore (ID regola o nome gruppo) sia non vuoto e composto
/// esclusivamente da caratteri ASCII alfanumerici, `_` o `-`.
pub fn is_valid_ascii_identifier(value: &str) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty()
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_and_recovery_roundtrip() {
        let dir =
            std::env::temp_dir().join(format!("rustbind_manager_phase3_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let snap_dir = dir.join("snapshots");
        let cfg = Config::default();
        let snap = ConfigManager::create_snapshot_at(&snap_dir, &cfg).expect("snapshot");
        assert_eq!(ConfigManager::list_snapshots_in(&snap_dir).len(), 1);
        assert_eq!(
            ConfigManager::restore_snapshot(&snap).expect("restore"),
            cfg
        );

        let recovery = dir.join("recovery.toml");
        ConfigManager::write_recovery_draft_at(&recovery, &cfg).expect("write recovery");
        assert_eq!(
            ConfigManager::load_recovery_draft_from(&recovery),
            Some(cfg)
        );
        ConfigManager::clear_recovery_draft_at(&recovery);
        assert!(ConfigManager::load_recovery_draft_from(&recovery).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn schema_v1_migrates_and_repeat_toggle_validate() {
        let v1 = "schema_version = 1\n";
        let migrated = ConfigManager::load_from_str(v1).expect("migrazione v1");
        assert_eq!(migrated.schema_version, 2);

        let make = |action: &str| {
            format!(
                "schema_version = 2\n\n[[rules]]\nid = \"r1\"\nname = \"R1\"\ngroups = [\"default\"]\n\n[rules.trigger]\ntype = \"hotkey\"\nbinding = \"Ctrl+A\"\n\n[[rules.actions]]\n{action}\n"
            )
        };
        assert!(ConfigManager::load_from_str(&make("type = \"toggle_key\"\nkey = \"B\"")).is_ok());
        let ok = ConfigManager::load_from_str(&make("type = \"repeat\"\nkey = \"B\"\ncount = 3"))
            .expect("repeat valido");
        assert_eq!(
            crate::engine::circuit_breaker::count_sequence_events(&ok.rules[0].actions),
            6
        );
        assert!(matches!(
            ConfigManager::load_from_str(&make("type = \"repeat\"\nkey = \"B\"\ncount = 21")),
            Err(ConfigError::InvalidRepeatCount { .. })
        ));
    }
}
