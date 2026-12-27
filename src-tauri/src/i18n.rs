//! Texts shown outside the settings window: the tray menu and the overlay.
//! The settings window has its own in `src/lib/i18n.ts`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ui {
    #[default]
    En,
    Ru,
    Uk,
}

#[derive(Clone, Copy, Debug)]
pub enum Text {
    Settings,
    Quit,
    Welcome,
    Sample,
    NoMicrophone,
    NoLanguage,
    NoModel,
    BrokenModel,
}

impl Text {
    pub fn get(self, ui: Ui) -> &'static str {
        let [en, ru, uk] = match self {
            Text::Settings => ["Settings", "Настройки", "Налаштування"],
            Text::Quit => ["Quit", "Выйти", "Вийти"],
            Text::Welcome => [
                "Press Ctrl twice and speak. Settings are in the tray",
                "Дважды нажмите Ctrl и говорите. Настройки — в трее",
                "Двічі натисніть Ctrl і говоріть. Налаштування — у треї",
            ],
            Text::Sample => [
                "words appear right away",
                "слова появляются сразу",
                "слова з’являються одразу",
            ],
            Text::NoMicrophone => [
                "Microphone is unavailable",
                "Микрофон недоступен",
                "Мікрофон недоступний",
            ],
            Text::NoLanguage => [
                "No language is selected",
                "Не выбран ни один язык",
                "Не вибрано жодної мови",
            ],
            Text::NoModel => [
                "The model for this language is not downloaded",
                "Модель для этого языка не скачана",
                "Модель для цієї мови не завантажено",
            ],
            Text::BrokenModel => [
                "The model failed to load",
                "Модель не загрузилась",
                "Модель не завантажилася",
            ],
        };
        match ui {
            Ui::En => en,
            Ui::Ru => ru,
            Ui::Uk => uk,
        }
    }
}
