//! `src/locales.ts` and `src/system-input-locales.ts`: approval display
//! texts by locale, generated from the original's dictionaries (key order kept).
//! Wire choices stay English; the client resolves the other locales.

/** Locale code to text, in the original's key order. */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Localized(pub &'static [(&'static str, &'static str)]);

impl Localized {
    /// The text for one locale.
    pub fn get(&self, locale: &str) -> Option<&'static str> {
        self.0
            .iter()
            .find(|(key, _)| *key == locale)
            .map(|(_, text)| *text)
    }
    /// The English text the wire carries.
    pub fn en(&self) -> &'static str {
        self.get("en").expect("every table has English")
    }
}

/** An approval question's display translations. */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Display {
    pub question: Localized,
    pub detail: Localized,
    pub approve: Localized,
}

/// `applicationAccessDisplay`.
pub const APPLICATION_ACCESS_DISPLAY: Display = Display {
    question: Localized(&[("en", "Allow agent to control this application via computer use?"), ("zh", "允许智能体自动操作此应用吗？"), ("ja", "エージェントが Computer Use でこのアプリを操作することを許可しますか？"), ("es", "¿Permitir que el agente controle esta aplicación mediante Computer Use?"), ("fr", "Autoriser l’agent à contrôler cette application via Computer Use ?"), ("de", "Darf der Agent diese Anwendung über Computer Use steuern?"), ("ru", "Разрешить агенту управлять этим приложением через Computer Use?"), ("pt", "Permitir que o agente controle este aplicativo via Computer Use?")]),
    detail: Localized(&[("en", "Once allowed, the agent can view and operate this app. You can manage app permissions anytime in plugin settings."), ("zh", "允许后，智能体将能够查看并操作此应用。你可随时在插件设置中管理应用权限。"), ("ja", "許可すると、エージェントはこのアプリの内容を確認して操作できます。アプリの権限はプラグイン設定からいつでも管理できます。"), ("es", "Si lo permites, el agente podrá ver y controlar esta aplicación. Puedes gestionar los permisos de las aplicaciones en cualquier momento en la configuración del complemento."), ("fr", "Une fois autorisé, l’agent peut consulter et utiliser cette application. Vous pouvez gérer les autorisations des applications à tout moment dans les paramètres du plugin."), ("de", "Nach der Freigabe kann der Agent diese App einsehen und bedienen. Sie können App-Berechtigungen jederzeit in den Plugin-Einstellungen verwalten."), ("ru", "После разрешения агент сможет просматривать это приложение и управлять им. Управлять разрешениями приложений можно в любое время в настройках плагина."), ("pt", "Depois de permitido, o agente poderá visualizar e operar este aplicativo. Você pode gerenciar as permissões de aplicativos a qualquer momento nas configurações do plugin.")]),
    approve: Localized(&[("en", "Allow for this session"), ("zh", "本会话允许"), ("ja", "このセッションで許可"), ("es", "Permitir durante esta sesión"), ("fr", "Autoriser pour cette session"), ("de", "Für diese Sitzung zulassen"), ("ru", "Разрешить для этого сеанса"), ("pt", "Permitir nesta sessão")]),
};

/// `sessionApplicationAccessDisplay`: session-only grants when persistent grants are unavailable.
pub const SESSION_APPLICATION_ACCESS_DISPLAY: Display = Display {
    question: Localized(&[("en", "Allow agent to control this application via computer use?"), ("zh", "允许智能体自动操作此应用吗？"), ("ja", "エージェントが Computer Use でこのアプリを操作することを許可しますか？"), ("es", "¿Permitir que el agente controle esta aplicación mediante Computer Use?"), ("fr", "Autoriser l’agent à contrôler cette application via Computer Use ?"), ("de", "Darf der Agent diese Anwendung über Computer Use steuern?"), ("ru", "Разрешить агенту управлять этим приложением через Computer Use?"), ("pt", "Permitir que o agente controle este aplicativo via Computer Use?")]),
    detail: Localized(&[("en", "Once allowed, the agent can view and operate this app for this session."), ("zh", "允许后，智能体将能在本会话内查看并操作此应用。"), ("ja", "許可すると、エージェントはこのセッション中にこのアプリの内容を確認して操作できます。"), ("es", "Si lo permites, el agente podrá ver y controlar esta aplicación durante esta sesión."), ("fr", "Une fois autorisé, l’agent peut consulter et utiliser cette application pendant cette session."), ("de", "Nach der Freigabe kann der Agent diese App für diese Sitzung einsehen und bedienen."), ("ru", "После разрешения агент сможет просматривать это приложение и управлять им в этом сеансе."), ("pt", "Depois de permitido, o agente poderá visualizar e operar este aplicativo nesta sessão.")]),
    approve: Localized(&[("en", "Allow for this session"), ("zh", "本会话允许"), ("ja", "このセッションで許可"), ("es", "Permitir durante esta sesión"), ("fr", "Autoriser pour cette session"), ("de", "Für diese Sitzung zulassen"), ("ru", "Разрешить для этого сеанса"), ("pt", "Permitir nesta sessão")]),
};

/// `windowAccessQuestion`.
pub const WINDOW_ACCESS_QUESTION: Localized = Localized(&[
    (
        "en",
        "Allow computer use to read, capture and control this window?",
    ),
    ("zh", "允许智能体读取、截图并操作此窗口吗？"),
    ("ja", "このウィンドウの読み取り、撮影、操作を許可しますか？"),
    ("es", "¿Permitir leer, capturar y controlar esta ventana?"),
    (
        "fr",
        "Autoriser la lecture, la capture et le contrôle de cette fenêtre ?",
    ),
    (
        "de",
        "Lesen, Aufnehmen und Steuern dieses Fensters erlauben?",
    ),
    ("ru", "Разрешить чтение, снимки и управление этим окном?"),
    ("pt", "Permitir ler, capturar e controlar esta janela?"),
]);

/// `launchAccessQuestion`.
pub const LAUNCH_ACCESS_QUESTION: Localized = Localized(&[
    (
        "en",
        "Allow computer use to launch this entry? Window access is requested separately.",
    ),
    ("zh", "允许启动此项吗？窗口访问将单独请求授权。"),
    (
        "ja",
        "この項目の起動を許可しますか？ウィンドウへのアクセスは別途確認します。",
    ),
    (
        "es",
        "¿Permitir iniciar esta entrada? El acceso a ventanas se solicita por separado.",
    ),
    (
        "fr",
        "Autoriser le lancement de cette entrée ? L’accès aux fenêtres sera demandé séparément.",
    ),
    (
        "de",
        "Diesen Eintrag starten? Fensterzugriff wird separat angefragt.",
    ),
    (
        "ru",
        "Разрешить запуск? Доступ к окнам запрашивается отдельно.",
    ),
    (
        "pt",
        "Permitir iniciar esta entrada? O acesso às janelas é solicitado separadamente.",
    ),
]);

/// `{ ...systemInputControlPrompt, approve: applicationAccessDisplay.approve }` (system-input.ts).
pub const SYSTEM_INPUT_DISPLAY: Display = Display {
    question: Localized(&[("en", "Allow the agent to directly control your keyboard and mouse?"), ("zh", "允许智能体直接控制你的键盘和鼠标吗？"), ("ja", "エージェントにキーボードとマウスの直接操作を許可しますか？"), ("es", "¿Permitir que el agente controle directamente tu teclado y ratón?"), ("fr", "Autoriser l’agent à contrôler directement votre clavier et votre souris ?"), ("de", "Darf der Agent Ihre Tastatur und Maus direkt steuern?"), ("ru", "Разрешить агенту напрямую управлять вашей клавиатурой и мышью?"), ("pt", "Permitir que o agente controle diretamente seu teclado e mouse?")]),
    detail: Localized(&[("en", "Once allowed, the agent can send keystrokes and move or click the mouse, which may interrupt what you are doing. This permission applies only to this session and expires when you close the session or restart DeepSeek Harness."), ("zh", "允许后，智能体可直接输入按键、移动和点击鼠标，可能会打断你当前的操作。授权仅在当前会话内有效，关闭会话或重启 DeepSeek Harness 后自动失效。"), ("ja", "許可すると、エージェントがキー入力やマウスの移動・クリックを直接行えるようになり、作業が中断される場合があります。この許可は現在のセッション中のみ有効で、セッションを閉じるか DeepSeek Harness を再起動すると自動的に失効します。"), ("es", "Si lo permites, el agente podrá pulsar teclas y mover o hacer clic con el ratón, lo que puede interrumpir tu actividad actual. Este permiso solo es válido en esta sesión y caduca al cerrarla o reiniciar DeepSeek Harness."), ("fr", "Une fois autorisé, l’agent peut saisir des touches, déplacer la souris et cliquer, ce qui peut interrompre votre activité en cours. Cette autorisation ne s’applique qu’à cette session et expire lorsque vous la fermez ou redémarrez DeepSeek Harness."), ("de", "Nach der Freigabe kann der Agent Tasten drücken sowie die Maus bewegen und klicken, was Ihre laufende Arbeit unterbrechen kann. Diese Erlaubnis gilt nur für diese Sitzung und endet beim Schließen der Sitzung oder Neustart von DeepSeek Harness."), ("ru", "После разрешения агент сможет нажимать клавиши, перемещать курсор и кликать мышью, что может прервать ваши текущие действия. Разрешение действует только в этом сеансе и сбрасывается при его закрытии или перезапуске DeepSeek Harness."), ("pt", "Depois de permitido, o agente poderá digitar teclas e mover ou clicar com o mouse, o que pode interromper o que você está fazendo. Esta permissão vale apenas para esta sessão e expira ao encerrá-la ou reiniciar o DeepSeek Harness.")]),
    approve: Localized(&[("en", "Allow for this session"), ("zh", "本会话允许"), ("ja", "このセッションで許可"), ("es", "Permitir durante esta sesión"), ("fr", "Autoriser pour cette session"), ("de", "Für diese Sitzung zulassen"), ("ru", "Разрешить для этого сеанса"), ("pt", "Permitir nesta sessão")]),
};
