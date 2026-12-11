use crate::{catalog::Example, settings::Preferences};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Editor,
    Examples,
    Learn,
    Debug,
    Performance,
    Settings,
}

/// Top-level workspaces. Pages remain independent for rendering and tests,
/// but related tools share a single navigation group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workspace {
    Editor,
    Learn,
    Diagnostic,
}

impl Workspace {
    pub const ALL: [Self; 3] = [Self::Editor, Self::Learn, Self::Diagnostic];

    pub fn title(self) -> &'static str {
        match self {
            Self::Editor => "Éditeur",
            Self::Learn => "Apprendre",
            Self::Diagnostic => "Diagnostic",
        }
    }

    pub fn pages(self) -> &'static [Page] {
        match self {
            Self::Editor => &[Page::Editor],
            Self::Learn => &[Page::Learn, Page::Examples],
            Self::Diagnostic => &[Page::Debug, Page::Performance],
        }
    }
}

impl Page {
    pub fn workspace(self) -> Option<Workspace> {
        Workspace::ALL
            .into_iter()
            .find(|group| group.pages().contains(&self))
    }

    pub const ALL: [Self; 6] = [
        Self::Editor,
        Self::Examples,
        Self::Learn,
        Self::Debug,
        Self::Performance,
        Self::Settings,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Editor => "Éditeur",
            Self::Examples => "Exemples",
            Self::Learn => "Apprendre",
            Self::Debug => "Debug",
            Self::Performance => "Performances",
            Self::Settings => "Réglages",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warning,
    Error,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warning => "AVERT.",
            Self::Error => "ERREUR",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub severity: Severity,
    pub title: String,
    pub explanation: String,
    pub suggestion: String,
    pub example: bool,
}

pub const LOG_LIMIT: usize = 64;
pub const STRESS_LOADS: [usize; 5] = [10, 100, 1_000, 10_000, 50_000];
pub const STRESS_NAMES: [&str; 5] = [
    "Normale",
    "Représentative",
    "Élevée",
    "Extrême",
    "Saturation",
];

pub struct State {
    pub page: Page,
    pub example: Example,
    pub effective: Preferences,
    pub draft: Preferences,
    pub diagnostics: VecDeque<Diagnostic>,
    pub detail: Option<usize>,
    pub demo_angle: f32,
    pub demo_strength: f32,
}

impl State {
    pub fn new(preferences: Preferences) -> Self {
        let mut state = Self {
            page: Page::Editor,
            example: Example::Geometry,
            effective: preferences,
            draft: preferences,
            diagnostics: VecDeque::new(),
            detail: None,
            demo_angle: 35.0,
            demo_strength: 0.5,
        };
        state.info(
            "Interface initialisée",
            "Le moteur de scène 3D est encore en développement.",
        );
        state
    }

    pub fn select_page(&mut self, page: Page) {
        self.page = page;
    }

    pub fn select_example(&mut self, example: Example) {
        self.example = example;
        self.page = Page::Examples;
        self.demo_angle = 35.0;
        self.demo_strength = 0.5;
    }

    pub fn apply(&mut self) -> Result<(), &'static str> {
        if !self.draft.valid() {
            return Err("Échelle de l'interface hors limites");
        }
        self.effective = self.draft;
        Ok(())
    }

    pub fn cancel(&mut self) {
        self.draft = self.effective;
    }

    pub fn reset(&mut self) {
        self.draft = Preferences::default();
    }

    pub fn push(&mut self, item: Diagnostic) {
        if self.diagnostics.len() == LOG_LIMIT {
            self.diagnostics.pop_front();
        }
        self.diagnostics.push_back(item);
        self.detail = Some(self.diagnostics.len() - 1);
    }

    pub fn info(&mut self, title: &str, explanation: &str) {
        self.push(Diagnostic {
            severity: Severity::Info,
            title: title.into(),
            explanation: explanation.into(),
            suggestion: String::new(),
            example: false,
        });
    }

    pub fn error(&mut self, title: &str, explanation: String, suggestion: &str) {
        self.push(Diagnostic {
            severity: Severity::Error,
            title: title.into(),
            explanation,
            suggestion: suggestion.into(),
            example: false,
        });
    }

    pub fn demo_issue(&mut self) {
        self.push(Diagnostic {
            severity: Severity::Error,
            title: "Exemple : texture manquante".into(),
            explanation: "Diagnostic pédagogique volontaire : un matériau pourrait référencer une texture absente. Aucun fichier réel n'a été testé.".into(),
            suggestion: "Vérifier la référence, la présence du fichier et le matériau. Le chargeur de textures réel reste EN DEV.".into(),
            example: true,
        });
    }

    pub fn clear(&mut self) {
        self.diagnostics.clear();
        self.detail = None;
    }

    pub fn real_errors(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| !d.example && d.severity == Severity::Error)
            .count()
    }
}

/// Isolated CPU/UI-state exercise. Never modifies the user's preferences or
/// claims to render the future 3D scene.
pub fn stress(transitions: usize) -> usize {
    let mut state = State::new(Preferences::default());
    let mut completed = 0;
    for index in 0..transitions {
        state.select_page(Page::ALL[index % Page::ALL.len()]);
        state.select_example(Example::ALL[index % Example::ALL.len()]);
        state.draft.grid = !state.effective.grid;
        state.apply().expect("valid stress preferences");
        state.cancel();
        state.info("Stress interface", "Transition de test");
        assert_eq!(state.draft, state.effective);
        assert!(state.diagnostics.len() <= LOG_LIMIT);
        completed += 1;
    }
    completed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspaces_partition_all_non_settings_pages() {
        for page in Page::ALL {
            let owners: Vec<_> = Workspace::ALL
                .into_iter()
                .filter(|group| group.pages().contains(&page))
                .collect();
            assert_eq!(owners.len(), usize::from(page != Page::Settings));
            assert_eq!(page.workspace(), owners.first().copied());
        }
        assert_eq!(Workspace::Learn.pages(), &[Page::Learn, Page::Examples]);
        assert_eq!(
            Workspace::Diagnostic.pages(),
            &[Page::Debug, Page::Performance]
        );
    }

    #[test]
    fn navigate_all_pages_and_examples() {
        let mut state = State::new(Preferences::default());
        for page in Page::ALL {
            state.select_page(page);
            assert_eq!(state.page, page);
        }
        for example in Example::ALL {
            state.select_example(example);
            assert_eq!(state.page, Page::Examples);
            assert_eq!(state.example, example);
        }
    }

    #[test]
    fn apply_cancel_and_reset_are_transactional() {
        let mut state = State::new(Preferences::default());
        state.draft.scale_percent = 115;
        assert_eq!(state.effective.scale_percent, 100);
        state.apply().unwrap();
        state.draft.scale_percent = 126;
        assert!(state.apply().is_err());
        assert_eq!(state.effective.scale_percent, 115);
        state.cancel();
        assert_eq!(state.draft, state.effective);
        state.reset();
        assert_eq!(state.effective.scale_percent, 115);
        state.apply().unwrap();
        assert_eq!(state.effective, Preferences::default());
    }

    #[test]
    fn pedagogical_errors_are_not_real_errors() {
        let mut state = State::new(Preferences::default());
        state.demo_issue();
        assert_eq!(state.real_errors(), 0);
        state.error("Erreur réelle", "Test".into(), "Corriger");
        assert_eq!(state.real_errors(), 1);
        state.clear();
        assert_eq!(state.real_errors(), 0);
        assert_eq!(state.detail, None);
    }

    #[test]
    fn bounded_logs_and_all_stress_loads() {
        let mut state = State::new(Preferences::default());
        for _ in 0..500 {
            state.demo_issue();
        }
        assert_eq!(state.diagnostics.len(), LOG_LIMIT);
        assert_eq!(state.detail, Some(LOG_LIMIT - 1));
        for count in STRESS_LOADS {
            assert_eq!(stress(count), count);
        }
    }
}
