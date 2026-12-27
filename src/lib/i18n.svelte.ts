// Texts of the settings window. The tray and the overlay have theirs in src-tauri/src/i18n.rs.
import { settings, type Anchor, type Mode, type Wave } from './state.svelte';

export type Ui = 'en' | 'ru' | 'uk';
export const UI_LANGUAGES: Record<Ui, string> = { en: 'English', ru: 'Русский', uk: 'Українська' };

const en = {
  sections: 'Sections',
  hotkeys: 'Hotkeys',
  overlay: 'Overlay',
  languages: 'Languages',
  general: 'General',
  needAccess: 'Allow Accessibility for PeraPera so that hotkeys and typing work.',
  allow: 'Allow',
  ok: 'OK',
  saveFailed: 'Settings were not saved',

  keysTitle: 'How to start talking',
  keysText: 'Pick one way. It works in any app.',
  modes: {
    double: { title: 'Double tap', text: 'Tap a key twice, quickly. Do the same to stop.' },
    hold: { title: 'Hold', text: 'Talk while you hold the key. It stops working in other apps.' },
    toggle: { title: 'Single key', text: 'One press starts recording, the next one stops it.' },
    combo: { title: 'Combination', text: 'Several keys together start and stop recording.' },
  } as Record<Mode, { title: string; text: string }>,
  pressKey: 'Press a key…',
  pressKeys: 'Press the keys…',
  changeKey: 'Change key',
  cancel: 'Cancel',
  interval: 'Pause between taps',
  intervalHint: 'Make it shorter if it triggers by accident.',
  ms: 'ms',
  cancelDictation: 'Cancel dictation',
  cancelHint: 'Stops recording and erases the typed text.',
  right: 'Right',
  space: 'Space',

  overlayTitle: 'On-screen overlay',
  overlayText: 'Appears while you talk. Clicks pass through it.',
  position: 'Overlay position',
  anchors: {
    'top-left': 'Top left',
    top: 'Top center',
    'top-right': 'Top right',
    'bottom-left': 'Bottom left',
    bottom: 'Bottom center',
    'bottom-right': 'Bottom right',
  } as Record<Anchor, string>,
  showPreview: 'Try on screen',
  hidePreview: 'Remove from screen',
  sample: 'words appear right away',
  wave: 'Wave',
  waves: { bars: 'Bars', line: 'Line', dots: 'Dots' } as Record<Wave, string>,
  showText: 'Latest words on the overlay',
  showTextHint: 'Handy when the text field is out of sight.',

  languagesText: 'The model runs on your computer. Your voice is not sent anywhere.',
  detect: 'Detect the language',
  detectHint: 'Once, at the start of each dictation.',
  spoken: 'Languages you speak',
  spokenHint: 'Keep only the ones you speak: there will be fewer mistakes.',
  dictationLanguage: 'Dictation language',
  models: 'Models',
  builtIn: 'Built in',
  download: 'Download',
  remove: 'Delete',
  modelFailed: 'The model was not changed',

  insert: 'When to insert text',
  live: 'Right away, by word',
  liveHint: 'The last words may change before your eyes.',
  sentence: 'By sentence',
  sentenceHint: 'No corrections in the field. The overlay shows words live.',
  recording: 'Recording',
  microphone: 'Microphone',
  systemDefault: 'System default',
  disconnected: 'Disconnected',
  silence: 'Stop after silence',
  never: 'Never',
  app: 'App',
  uiLanguage: 'Interface language',
  autostart: 'Start with the system',
  autostartFailed: 'Startup setting was not changed',
  admin: 'Administrator mode',
  adminHint: 'Needed to type into apps that run as administrator. Lasts until you quit.',
  adminOn: 'On. PeraPera can type into any app until you quit.',
  restart: 'Restart',
  lowCpu: 'Save CPU',
  lowCpuHint: 'For slower laptops. Words are refined less often.',
};

const ru: typeof en = {
  sections: 'Разделы',
  hotkeys: 'Клавиши',
  overlay: 'Плашка',
  languages: 'Языки',
  general: 'Общие',
  needAccess: 'Разрешите PeraPera «Универсальный доступ», чтобы работали клавиши и печать текста.',
  allow: 'Разрешить',
  ok: 'Понятно',
  saveFailed: 'Настройки не сохранились',

  keysTitle: 'Как начать говорить',
  keysText: 'Выберите один способ. Он работает в любом приложении.',
  modes: {
    double: { title: 'Двойное нажатие', text: 'Быстро нажмите клавишу два раза. Так же и остановите.' },
    hold: { title: 'Удержание', text: 'Говорите, пока держите клавишу. В других программах она не сработает.' },
    toggle: { title: 'Одна клавиша', text: 'Одно нажатие включает запись, следующее выключает.' },
    combo: { title: 'Сочетание', text: 'Несколько клавиш вместе включают и выключают запись.' },
  },
  pressKey: 'Нажмите клавишу…',
  pressKeys: 'Нажмите клавиши…',
  changeKey: 'Изменить клавишу',
  cancel: 'Отмена',
  interval: 'Пауза между нажатиями',
  intervalHint: 'Если срабатывает случайно, сделайте короче.',
  ms: 'мс',
  cancelDictation: 'Отменить диктовку',
  cancelHint: 'Запись остановится, а набранный текст сотрётся.',
  right: 'Правый',
  space: 'Пробел',

  overlayTitle: 'Плашка на экране',
  overlayText: 'Появляется, пока вы говорите. Клики проходят сквозь неё.',
  position: 'Место плашки',
  anchors: {
    'top-left': 'Сверху слева',
    top: 'Сверху по центру',
    'top-right': 'Сверху справа',
    'bottom-left': 'Снизу слева',
    bottom: 'Снизу по центру',
    'bottom-right': 'Снизу справа',
  },
  showPreview: 'Проверить на экране',
  hidePreview: 'Убрать с экрана',
  sample: 'слова появляются сразу',
  wave: 'Волна',
  waves: { bars: 'Столбики', line: 'Линия', dots: 'Точки' },
  showText: 'Последние слова на плашке',
  showTextHint: 'Удобно, если поле ввода не видно.',

  languagesText: 'Модель работает на вашем компьютере. Голос никуда не отправляется.',
  detect: 'Определять язык автоматически',
  detectHint: 'Один раз, в начале каждой диктовки.',
  spoken: 'На каких языках вы говорите',
  spokenHint: 'Оставьте только те, на которых говорите: так ошибок меньше.',
  dictationLanguage: 'Язык диктовки',
  models: 'Модели',
  builtIn: 'Встроена',
  download: 'Скачать',
  remove: 'Удалить',
  modelFailed: 'С моделью ничего не вышло',

  insert: 'Когда вставлять текст',
  live: 'Сразу, по слову',
  liveHint: 'Последние слова могут исправляться у вас на глазах.',
  sentence: 'По предложению',
  sentenceHint: 'Без исправлений в поле. Слова на лету видны на плашке.',
  recording: 'Запись',
  microphone: 'Микрофон',
  systemDefault: 'Как в системе',
  disconnected: 'Отключён',
  silence: 'Остановить после тишины',
  never: 'Не останавливать',
  app: 'Приложение',
  uiLanguage: 'Язык интерфейса',
  autostart: 'Запускать вместе с системой',
  autostartFailed: 'Автозапуск не изменился',
  admin: 'Режим администратора',
  adminHint: 'Нужен, чтобы печатать в программы, запущенные от администратора. Действует до выхода.',
  adminOn: 'Включён. PeraPera печатает в любые программы, пока вы не выйдете.',
  restart: 'Перезапустить',
  lowCpu: 'Беречь процессор',
  lowCpuHint: 'Для слабых ноутбуков. Слова уточняются реже.',
};

const uk: typeof en = {
  sections: 'Розділи',
  hotkeys: 'Клавіші',
  overlay: 'Плашка',
  languages: 'Мови',
  general: 'Загальні',
  needAccess: 'Надайте PeraPera «Універсальний доступ», щоб працювали клавіші та введення тексту.',
  allow: 'Надати',
  ok: 'Зрозуміло',
  saveFailed: 'Налаштування не збереглися',

  keysTitle: 'Як почати говорити',
  keysText: 'Виберіть один спосіб. Він працює в будь-якій програмі.',
  modes: {
    double: { title: 'Подвійне натискання', text: 'Швидко натисніть клавішу двічі. Так само й зупиніть.' },
    hold: { title: 'Утримання', text: 'Говоріть, доки тримаєте клавішу. В інших програмах вона не спрацює.' },
    toggle: { title: 'Одна клавіша', text: 'Одне натискання вмикає запис, наступне вимикає.' },
    combo: { title: 'Сполучення', text: 'Кілька клавіш разом вмикають і вимикають запис.' },
  },
  pressKey: 'Натисніть клавішу…',
  pressKeys: 'Натисніть клавіші…',
  changeKey: 'Змінити клавішу',
  cancel: 'Скасувати',
  interval: 'Пауза між натисканнями',
  intervalHint: 'Якщо спрацьовує випадково, зробіть коротшою.',
  ms: 'мс',
  cancelDictation: 'Скасувати диктування',
  cancelHint: 'Запис зупиниться, а набраний текст зітреться.',
  right: 'Правий',
  space: 'Пробіл',

  overlayTitle: 'Плашка на екрані',
  overlayText: 'З’являється, поки ви говорите. Кліки проходять крізь неї.',
  position: 'Місце плашки',
  anchors: {
    'top-left': 'Угорі ліворуч',
    top: 'Угорі по центру',
    'top-right': 'Угорі праворуч',
    'bottom-left': 'Унизу ліворуч',
    bottom: 'Унизу по центру',
    'bottom-right': 'Унизу праворуч',
  },
  showPreview: 'Перевірити на екрані',
  hidePreview: 'Прибрати з екрана',
  sample: 'слова з’являються одразу',
  wave: 'Хвиля',
  waves: { bars: 'Стовпчики', line: 'Лінія', dots: 'Крапки' },
  showText: 'Останні слова на плашці',
  showTextHint: 'Зручно, якщо поля введення не видно.',

  languagesText: 'Модель працює на вашому комп’ютері. Голос нікуди не надсилається.',
  detect: 'Визначати мову автоматично',
  detectHint: 'Один раз, на початку кожного диктування.',
  spoken: 'Якими мовами ви говорите',
  spokenHint: 'Залиште лише ті, якими говорите: так помилок менше.',
  dictationLanguage: 'Мова диктування',
  models: 'Моделі',
  builtIn: 'Вбудована',
  download: 'Завантажити',
  remove: 'Видалити',
  modelFailed: 'З моделлю нічого не вийшло',

  insert: 'Коли вставляти текст',
  live: 'Одразу, по слову',
  liveHint: 'Останні слова можуть виправлятися у вас на очах.',
  sentence: 'По реченню',
  sentenceHint: 'Без виправлень у полі. Слова наживо видно на плашці.',
  recording: 'Запис',
  microphone: 'Мікрофон',
  systemDefault: 'Як у системі',
  disconnected: 'Від’єднано',
  silence: 'Зупинити після тиші',
  never: 'Не зупиняти',
  app: 'Програма',
  uiLanguage: 'Мова інтерфейсу',
  autostart: 'Запускати разом із системою',
  autostartFailed: 'Автозапуск не змінився',
  admin: 'Режим адміністратора',
  adminHint: 'Потрібен, щоб друкувати в програми, запущені від адміністратора. Діє до виходу.',
  adminOn: 'Увімкнено. PeraPera друкує в будь-які програми, поки ви не вийдете.',
  restart: 'Перезапустити',
  lowCpu: 'Берегти процесор',
  lowCpuHint: 'Для слабких ноутбуків. Слова уточнюються рідше.',
};

const texts = { en, ru, uk };

export const t = () => texts[settings.ui];

/** "Russian", "русский": capitalized, in the interface language. */
export function languageName(code: string): string {
  const base = code.split('-')[0];
  const name = new Intl.DisplayNames([settings.ui], { type: 'language' }).of(base) ?? code;
  return name[0].toUpperCase() + name.slice(1);
}

const unit = (value: number, options: Intl.NumberFormatOptions) =>
  new Intl.NumberFormat(settings.ui, { style: 'unit', maximumFractionDigits: 0, ...options }).format(value);
export const megabytes = (bytes: number) => unit(bytes / 1e6, { unit: 'megabyte' });
export const seconds = (n: number) => unit(n, { unit: 'second', unitDisplay: 'long' });

const isMac = navigator.userAgent.includes('Mac');
const KEYS: Record<string, string> = {
  ctrl: 'Ctrl',
  alt: isMac ? '⌥' : 'Alt',
  shift: 'Shift',
  meta: isMac ? '⌘' : 'Win',
  up: '↑',
  down: '↓',
  left: '←',
  right: '→',
};

export function keyName(id: string): string {
  if (id.endsWith('_right')) return `${t().right} ${keyName(id.slice(0, -6))}`;
  if (id === 'space') return t().space;
  if (KEYS[id]) return KEYS[id];
  return id
    .split('_')
    .map((w) => w[0].toUpperCase() + w.slice(1))
    .join(' ');
}
