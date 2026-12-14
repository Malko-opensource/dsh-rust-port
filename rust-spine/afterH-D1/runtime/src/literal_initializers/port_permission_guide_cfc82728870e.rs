#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_en() -> Value {
    const LITERAL: D = D::Object(&[("instruction", D::Text("Drag {application} to the list above to allow {permission}")),
("backLabel", D::Text("Back")),
("finderLabel", D::Text("Show in Finder")),
("unavailableMessage", D::Text("Application unavailable. Enable Computer Use again and retry.")),
("settingsMessage", D::Text("Open System Settings > Privacy & Security > {permission} manually.")),
("accessibility", D::Text("Accessibility")),
("screenRecording", D::Text("Screen Recording"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_zh() -> Value {
    const LITERAL: D = D::Object(&[("instruction", D::Text("将 {application} 拖入上方列表以允许{permission}")),
("backLabel", D::Text("返回")),
("finderLabel", D::Text("在 Finder 中显示")),
("unavailableMessage", D::Text("找不到此应用。请重新启用“自动电脑操作”插件后重试")),
("settingsMessage", D::Text("请手动打开系统设置 > 隐私与安全性 > {permission}")),
("accessibility", D::Text("辅助功能")),
("screenRecording", D::Text("屏幕录制"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ja() -> Value {
    const LITERAL: D = D::Object(&[("instruction", D::Text("{permission}を許可するには、{application}を上の一覧にドラッグしてください")),
("backLabel", D::Text("戻る")),
("finderLabel", D::Text("Finder で表示")),
("unavailableMessage", D::Text("アプリが見つかりません。Computer Use を再度有効にしてください。")),
("settingsMessage", D::Text("システム設定 > プライバシーとセキュリティ > {permission} を開いてください。")),
("accessibility", D::Text("アクセシビリティ")),
("screenRecording", D::Text("画面収録"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_es() -> Value {
    const LITERAL: D = D::Object(&[("instruction", D::Text("Arrastra {application} a la lista de arriba para permitir {permission}")),
("backLabel", D::Text("Volver")),
("finderLabel", D::Text("Mostrar en Finder")),
("unavailableMessage", D::Text("Aplicación no disponible. Vuelve a activar Computer Use e inténtalo de nuevo.")),
("settingsMessage", D::Text("Abre Configuración del sistema > Privacidad y seguridad > {permission}.")),
("accessibility", D::Text("Accesibilidad")),
("screenRecording", D::Text("Grabación de pantalla"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_fr() -> Value {
    const LITERAL: D = D::Object(&[("instruction", D::Text("Glissez {application} dans la liste ci-dessus pour autoriser {permission}")),
("backLabel", D::Text("Retour")),
("finderLabel", D::Text("Afficher dans le Finder")),
("unavailableMessage", D::Text("Application introuvable. Réactivez Computer Use et réessayez.")),
("settingsMessage", D::Text("Ouvrez Réglages Système > Confidentialité et sécurité > {permission}.")),
("accessibility", D::Text("Accessibilité")),
("screenRecording", D::Text("Enregistrement d'écran"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_de() -> Value {
    const LITERAL: D = D::Object(&[("instruction", D::Text("Ziehe {application} in die Liste oben, um {permission} zu erlauben")),
("backLabel", D::Text("Zurück")),
("finderLabel", D::Text("Im Finder anzeigen")),
("unavailableMessage", D::Text("Anwendung nicht verfügbar. Aktiviere Computer Use erneut.")),
("settingsMessage", D::Text("Öffne Systemeinstellungen > Datenschutz & Sicherheit > {permission}.")),
("accessibility", D::Text("Barrierefreiheit")),
("screenRecording", D::Text("Bildschirmaufzeichnung"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ru() -> Value {
    const LITERAL: D = D::Object(&[("instruction", D::Text("Перетащите {application} в список выше, чтобы разрешить {permission}")),
("backLabel", D::Text("Назад")),
("finderLabel", D::Text("Показать в Finder")),
("unavailableMessage", D::Text("Приложение недоступно. Снова включите Computer Use и повторите попытку.")),
("settingsMessage", D::Text("Откройте Системные настройки > Конфиденциальность и безопасность > {permission}.")),
("accessibility", D::Text("Доступность")),
("screenRecording", D::Text("Запись экрана"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_pt() -> Value {
    const LITERAL: D = D::Object(&[("instruction", D::Text("Arraste {application} para a lista acima para permitir {permission}")),
("backLabel", D::Text("Voltar")),
("finderLabel", D::Text("Mostrar no Finder")),
("unavailableMessage", D::Text("Aplicativo indisponível. Ative Computer Use novamente e tente de novo.")),
("settingsMessage", D::Text("Abra Ajustes do Sistema > Privacidade e Segurança > {permission}.")),
("accessibility", D::Text("Acessibilidade")),
("screenRecording", D::Text("Gravação de tela"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
