use serde::{Deserialize, Serialize};

use crate::core::action::InputAction;
use crate::core::binding::KeyBinding;

/// Lunghezza massima consentita per il campo testuale del filtro processo.
pub const MAX_WINDOW_FILTER_LEN: usize = 256;

/// Contesto corrente della finestra in primo piano.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForegroundWindow {
    /// Nome del solo file eseguibile del processo (es. `"code.exe"`), mai percorso completo.
    pub process_name: Option<String>,
    /// Titolo della finestra in primo piano.
    pub title: Option<String>,
    /// Nome della classe Win32 della finestra in primo piano.
    pub class_name: Option<String>,
    /// Vero se la finestra in primo piano copre l'intero monitor (fullscreen).
    pub is_fullscreen: bool,
}

/// Modalità di applicazione del filtro contestuale per applicazione.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowFilterMode {
    /// La regola è attiva solo quando il processo in primo piano corrisponde all'elenco.
    #[default]
    Include,
    /// La regola è attiva ovunque tranne quando il processo in primo piano corrisponde all'elenco.
    Exclude,
}

/// Filtro contestuale opzionale basato sul nome eseguibile dell'applicazione attiva.
///
/// Accetta uno o più nomi `.exe` separati da virgola (OR case-insensitive).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowFilter {
    #[serde(default)]
    pub mode: WindowFilterMode,
    /// Nome eseguibile del processo (es. `"code.exe"` o `"code, chrome"`), case-insensitive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_name: Option<String>,
    /// Sottostringhe del titolo finestra separate da virgola (OR case-insensitive).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_contains: Option<String>,
    /// Nomi di classe Win32 separati da virgola (OR case-insensitive, match esatto).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class_name: Option<String>,
    /// Richiede che la finestra sia (o non sia) fullscreen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fullscreen: Option<bool>,
}

impl WindowFilter {
    /// Restituisce l'elenco normalizzato dei token di processo separati da virgola.
    pub fn process_tokens(&self) -> Vec<&str> {
        self.process_name
            .as_deref()
            .map(|raw| {
                raw.split(',')
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Restituisce l'elenco normalizzato dei token di titolo separati da virgola.
    pub fn title_tokens(&self) -> Vec<&str> {
        split_filter_tokens(self.title_contains.as_deref())
    }

    /// Restituisce l'elenco normalizzato dei token di classe separati da virgola.
    pub fn class_tokens(&self) -> Vec<&str> {
        split_filter_tokens(self.class_name.as_deref())
    }

    /// Indica se il filtro non contiene alcun criterio non vuoto.
    pub fn is_empty(&self) -> bool {
        self.process_tokens().is_empty()
            && self.title_tokens().is_empty()
            && self.class_tokens().is_empty()
            && self.fullscreen.is_none()
    }

    /// Verifica se il filtro contestuale è soddisfatto rispetto alla finestra in primo piano.
    pub fn matches(&self, fg: &ForegroundWindow) -> bool {
        let proc_tokens = self.process_tokens();
        if !proc_tokens.is_empty() {
            let matched = fg.process_name.as_deref().is_some_and(|fg_proc| {
                let fg_low = fg_proc.trim().to_ascii_lowercase();
                if fg_low.is_empty() {
                    return false;
                }
                let fg_stem = fg_low.strip_suffix(".exe").unwrap_or(&fg_low);
                proc_tokens.iter().any(|tok| {
                    let tok_low = tok.to_ascii_lowercase();
                    let tok_stem = tok_low.strip_suffix(".exe").unwrap_or(&tok_low);
                    fg_low == tok_low || fg_stem == tok_stem
                })
            });
            let process_ok = match self.mode {
                WindowFilterMode::Include => matched,
                WindowFilterMode::Exclude => !matched,
            };
            if !process_ok {
                return false;
            }
        }

        let title_tokens = self.title_tokens();
        if !title_tokens.is_empty() {
            let title_low = fg.title.as_deref().unwrap_or_default().to_ascii_lowercase();
            let title_ok = !title_low.trim().is_empty()
                && title_tokens
                    .iter()
                    .any(|tok| title_low.contains(&tok.to_ascii_lowercase()));
            if !title_ok {
                return false;
            }
        }

        let class_tokens = self.class_tokens();
        if !class_tokens.is_empty() {
            let class_low = fg
                .class_name
                .as_deref()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            let class_ok = !class_low.is_empty()
                && class_tokens
                    .iter()
                    .any(|tok| tok.eq_ignore_ascii_case(&class_low));
            if !class_ok {
                return false;
            }
        }

        if let Some(required) = self.fullscreen
            && fg.is_fullscreen != required
        {
            return false;
        }

        true
    }
}

fn split_filter_tokens(raw: Option<&str>) -> Vec<&str> {
    raw.map(|v| {
        v.split(',')
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .collect()
    })
    .unwrap_or_default()
}

/// Verifica se esiste almeno un processo in primo piano in grado di soddisfare
/// contemporaneamente tutti i filtri contestuali forniti.
pub fn window_filters_intersection_non_empty(filters: &[&WindowFilter]) -> bool {
    let active: Vec<&WindowFilter> = filters
        .iter()
        .copied()
        .filter(|wf| !wf.is_empty())
        .collect();
    if active.is_empty() {
        return true;
    }

    let mut candidate_stems: Vec<String> = Vec::new();
    let mut title_join: Vec<String> = Vec::new();
    let mut candidate_classes: Vec<String> = Vec::new();
    let mut requires_fullscreen = false;
    let mut requires_not_fullscreen = false;
    for wf in &active {
        for tok in wf.process_tokens() {
            let low = tok.to_ascii_lowercase();
            let stem = low.strip_suffix(".exe").unwrap_or(&low);
            if !stem.is_empty() && !candidate_stems.iter().any(|s| s == stem) {
                candidate_stems.push(stem.to_string());
            }
        }
        for tok in wf.title_tokens() {
            if !title_join.iter().any(|t| t.eq_ignore_ascii_case(tok)) {
                title_join.push(tok.to_string());
            }
        }
        for tok in wf.class_tokens() {
            if !candidate_classes
                .iter()
                .any(|c| c.eq_ignore_ascii_case(tok))
            {
                candidate_classes.push(tok.to_string());
            }
        }
        match wf.fullscreen {
            Some(true) => requires_fullscreen = true,
            Some(false) => requires_not_fullscreen = true,
            None => {}
        }
    }
    if requires_fullscreen && requires_not_fullscreen {
        return false;
    }

    let process_candidates = if candidate_stems.is_empty() {
        vec!["__rustbind_other_process__.exe".to_string()]
    } else {
        let mut v: Vec<String> = candidate_stems.iter().map(|s| format!("{s}.exe")).collect();
        v.push("__rustbind_other_process__.exe".to_string());
        v
    };
    let class_candidates = if candidate_classes.is_empty() {
        vec![None]
    } else {
        let mut v: Vec<Option<String>> = candidate_classes.iter().cloned().map(Some).collect();
        v.push(Some("__RustBindOtherClass__".to_string()));
        v
    };
    let title_candidates: Vec<Option<String>> = if title_join.is_empty() {
        vec![None]
    } else {
        vec![Some(title_join.join(" "))]
    };
    let fullscreen_candidates: &[bool] = if requires_fullscreen {
        &[true]
    } else if requires_not_fullscreen {
        &[false]
    } else {
        &[false, true]
    };

    for proc in &process_candidates {
        for title in &title_candidates {
            for class in &class_candidates {
                for fs in fullscreen_candidates {
                    let fg = ForegroundWindow {
                        process_name: Some(proc.clone()),
                        title: title.clone(),
                        class_name: class.clone(),
                        is_fullscreen: *fs,
                    };
                    if active.iter().all(|wf| wf.matches(&fg)) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Trigger che attiva l'esecuzione di una regola.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Trigger {
    /// Attivazione tramite hotkey globale registrata.
    Hotkey { binding: KeyBinding },
}

/// Restituisce il nome del gruppo predefinito per le regole (`"default"`).
pub fn default_rule_group() -> String {
    "default".to_string()
}

/// Restituisce l'elenco predefinito dei gruppi per una nuova regola (`["default"]`).
pub fn default_rule_groups() -> Vec<String> {
    vec![default_rule_group()]
}

/// Regola dichiarativa che mappa un trigger a una sequenza ordinata di azioni.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// Identificatore univoco della regola (alfanumerico, trattini, underscore).
    pub id: String,
    /// Nome descrittivo leggibile dall'utente per la visualizzazione nella UI.
    pub name: String,
    /// Elenco dei gruppi di appartenenza (default `["default"]`; vuoto se disabilitata/senza gruppo).
    #[serde(default = "default_rule_groups")]
    pub groups: Vec<String>,
    /// Flag di attivazione della regola.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Se `true`, attende il rilascio dei tasti modificatori fisici del trigger prima di eseguire la sequenza.
    #[serde(default)]
    pub wait_for_modifier_release: bool,
    /// Limite opzionale di durata complessiva della sequenza in millisecondi.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_duration_ms: Option<u64>,
    /// Limite opzionale di eventi di input sintetico generati dalla sequenza.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_events: Option<u32>,
    /// Limite opzionale alla somma dei ritardi `Delay` della sequenza in millisecondi.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_total_delay_ms: Option<u64>,
    /// Modalità compatibilità: nessuna variante pass-through automatica e nessun input sintetico
    /// aggiuntivo per i modificatori del trigger.
    #[serde(default)]
    pub compatibility_mode: bool,
    /// Filtro contestuale opzionale su applicazione e/o titolo della finestra attiva.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_filter: Option<WindowFilter>,
    /// Condizione di attivazione.
    pub trigger: Trigger,
    /// Sequenza di azioni da eseguire.
    pub actions: Vec<InputAction>,
}

impl Rule {
    /// Indica se la regola ha un filtro contestuale attivo su processo o titolo finestra.
    pub fn is_contextual(&self) -> bool {
        self.window_filter.as_ref().is_some_and(|wf| !wf.is_empty())
    }

    /// Verifica se la regola può essere attivata con la finestra in primo piano specificata.
    pub fn matches_foreground(&self, fg: &ForegroundWindow) -> bool {
        self.window_filter.as_ref().is_none_or(|wf| wf.matches(fg))
    }

    /// Restituisce tutti i nomi dei gruppi a cui appartiene la regola (normalizzati e senza duplicati).
    pub fn effective_groups(&self) -> Vec<String> {
        let mut out = Vec::new();
        for g in &self.groups {
            let trimmed = g.trim();
            if !trimmed.is_empty() && !out.iter().any(|x| x == trimmed) {
                out.push(trimmed.to_string());
            }
        }
        out
    }

    /// Indica se la regola appartiene al gruppo specificato.
    pub fn belongs_to_group(&self, group: &str) -> bool {
        let target = group.trim();
        self.effective_groups().iter().any(|g| g == target)
    }

    /// Restituisce il gruppo primario della regola, se presente.
    pub fn primary_group(&self) -> Option<String> {
        self.effective_groups().into_iter().next()
    }

    /// Imposta in modo coerente i gruppi normalizzati di appartenenza della regola.
    pub fn set_groups(&mut self, groups: Vec<String>) {
        let mut normalized = Vec::new();
        for g in groups {
            let trimmed = g.trim();
            if !trimmed.is_empty() && !normalized.iter().any(|x| x == trimmed) {
                normalized.push(trimmed.to_string());
            }
        }
        self.groups = normalized;
    }
}

const fn default_true() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_filter_matching_by_process_name() {
        let fg_vscode = ForegroundWindow {
            process_name: Some("Code.exe".to_string()),
            title: Some("main.rs - Visual Studio Code".to_string()),
            class_name: Some("Chrome_WidgetWin_1".to_string()),
            is_fullscreen: false,
        };

        // Include su processo (supporta .exe opzionale e lista separata da virgola, case-insensitive)
        let f_proc = WindowFilter {
            mode: WindowFilterMode::Include,
            process_name: Some("notepad.exe, code".to_string()),
            title_contains: None,
            class_name: None,
            fullscreen: None,
        };
        assert!(f_proc.matches(&fg_vscode));

        // Non deve fare falsi match parziali sul nome processo (es. "ode" != "code.exe")
        let f_partial = WindowFilter {
            mode: WindowFilterMode::Include,
            process_name: Some("ode.exe".to_string()),
            title_contains: None,
            class_name: None,
            fullscreen: None,
        };
        assert!(!f_partial.matches(&fg_vscode));

        // Modalità Exclude
        let f_exclude = WindowFilter {
            mode: WindowFilterMode::Exclude,
            process_name: Some("code.exe".to_string()),
            title_contains: None,
            class_name: None,
            fullscreen: None,
        };
        assert!(!f_exclude.matches(&fg_vscode));
        assert!(f_exclude.matches(&ForegroundWindow {
            process_name: Some("chrome.exe".to_string()),
            title: None,
            class_name: None,
            is_fullscreen: false,
        }));
    }

    #[test]
    fn test_window_filter_title_class_fullscreen_and_intersection() {
        let fg = ForegroundWindow {
            process_name: Some("game.exe".to_string()),
            title: Some("RustBind - Matches".to_string()),
            class_name: Some("UnrealWindow".to_string()),
            is_fullscreen: true,
        };
        let wf = WindowFilter {
            mode: WindowFilterMode::Include,
            process_name: Some("game.exe".to_string()),
            title_contains: Some("rustbind, other".to_string()),
            class_name: Some("UnrealWindow".to_string()),
            fullscreen: Some(true),
        };
        assert!(wf.matches(&fg));
        assert!(
            !WindowFilter {
                title_contains: Some("missing".to_string()),
                ..wf.clone()
            }
            .matches(&fg)
        );
        assert!(
            !WindowFilter {
                class_name: Some("OtherClass".to_string()),
                ..wf.clone()
            }
            .matches(&fg)
        );
        assert!(
            !WindowFilter {
                fullscreen: Some(false),
                ..wf.clone()
            }
            .matches(&fg)
        );
        assert!(
            !WindowFilter {
                mode: WindowFilterMode::Exclude,
                ..wf.clone()
            }
            .matches(&fg)
        );

        // Filtri solo titolo/classe/fullscreen senza processo
        let title_only = WindowFilter {
            title_contains: Some("rustbind".to_string()),
            ..Default::default()
        };
        assert!(!title_only.is_empty());
        assert!(title_only.matches(&fg));
        let fullscreen_only = WindowFilter {
            fullscreen: Some(true),
            ..Default::default()
        };
        assert!(fullscreen_only.matches(&fg));

        // Intersezione: conflitto fullscreen e processi disgiunti
        let include_a = WindowFilter {
            mode: WindowFilterMode::Include,
            process_name: Some("a.exe".to_string()),
            ..Default::default()
        };
        let include_b = WindowFilter {
            mode: WindowFilterMode::Include,
            process_name: Some("b.exe".to_string()),
            ..Default::default()
        };
        assert!(!window_filters_intersection_non_empty(&[
            &include_a, &include_b
        ]));
        let full = WindowFilter {
            fullscreen: Some(true),
            ..Default::default()
        };
        let windowed = WindowFilter {
            fullscreen: Some(false),
            ..Default::default()
        };
        assert!(!window_filters_intersection_non_empty(&[&full, &windowed]));
        let titled = WindowFilter {
            title_contains: Some("abc".to_string()),
            ..Default::default()
        };
        let other_title = WindowFilter {
            title_contains: Some("xyz".to_string()),
            ..Default::default()
        };
        assert!(window_filters_intersection_non_empty(&[
            &titled,
            &other_title,
            &full
        ]));
    }
}
