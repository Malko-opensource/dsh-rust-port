#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_en() -> Value {
    const LITERAL: D = D::Object(&[("question", D::Text("Allow agent to control this application via computer use?")),
("detail", D::Text("Once allowed, the agent can view and operate this app. You can manage app permissions anytime in plugin settings.")),
("sessionDetail", D::Text("Once allowed, the agent can view and operate this app for this session.")),
("approve", D::Text("Allow for this session"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_zh() -> Value {
    const LITERAL: D = D::Object(&[("question", D::Text("允许智能体自动操作此应用吗？")),
("detail", D::Text("允许后，智能体将能够查看并操作此应用。你可随时在插件设置中管理应用权限。")),
("sessionDetail", D::Text("允许后，智能体将能在本会话内查看并操作此应用。")),
("approve", D::Text("本会话允许"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ja() -> Value {
    const LITERAL: D = D::Object(&[("question", D::Text("エージェントが Computer Use でこのアプリを操作することを許可しますか？")),
("detail", D::Text("許可すると、エージェントはこのアプリの内容を確認して操作できます。アプリの権限はプラグイン設定からいつでも管理できます。")),
("sessionDetail", D::Text("許可すると、エージェントはこのセッション中にこのアプリの内容を確認して操作できます。")),
("approve", D::Text("このセッションで許可"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_es() -> Value {
    const LITERAL: D = D::Object(&[("question", D::Text("¿Permitir que el agente controle esta aplicación mediante Computer Use?")),
("detail", D::Text("Si lo permites, el agente podrá ver y controlar esta aplicación. Puedes gestionar los permisos de las aplicaciones en cualquier momento en la configuración del complemento.")),
("sessionDetail", D::Text("Si lo permites, el agente podrá ver y controlar esta aplicación durante esta sesión.")),
("approve", D::Text("Permitir durante esta sesión"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_fr() -> Value {
    const LITERAL: D = D::Object(&[("question", D::Text("Autoriser l’agent à contrôler cette application via Computer Use ?")),
("detail", D::Text("Une fois autorisé, l’agent peut consulter et utiliser cette application. Vous pouvez gérer les autorisations des applications à tout moment dans les paramètres du plugin.")),
("sessionDetail", D::Text("Une fois autorisé, l’agent peut consulter et utiliser cette application pendant cette session.")),
("approve", D::Text("Autoriser pour cette session"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_de() -> Value {
    const LITERAL: D = D::Object(&[("question", D::Text("Darf der Agent diese Anwendung über Computer Use steuern?")),
("detail", D::Text("Nach der Freigabe kann der Agent diese App einsehen und bedienen. Sie können App-Berechtigungen jederzeit in den Plugin-Einstellungen verwalten.")),
("sessionDetail", D::Text("Nach der Freigabe kann der Agent diese App für diese Sitzung einsehen und bedienen.")),
("approve", D::Text("Für diese Sitzung zulassen"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ru() -> Value {
    const LITERAL: D = D::Object(&[("question", D::Text("Разрешить агенту управлять этим приложением через Computer Use?")),
("detail", D::Text("После разрешения агент сможет просматривать это приложение и управлять им. Управлять разрешениями приложений можно в любое время в настройках плагина.")),
("sessionDetail", D::Text("После разрешения агент сможет просматривать это приложение и управлять им в этом сеансе.")),
("approve", D::Text("Разрешить для этого сеанса"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_pt() -> Value {
    const LITERAL: D = D::Object(&[("question", D::Text("Permitir que o agente controle este aplicativo via Computer Use?")),
("detail", D::Text("Depois de permitido, o agente poderá visualizar e operar este aplicativo. Você pode gerenciar as permissões de aplicativos a qualquer momento nas configurações do plugin.")),
("sessionDetail", D::Text("Depois de permitido, o agente poderá visualizar e operar este aplicativo nesta sessão.")),
("approve", D::Text("Permitir nesta sessão"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_windowAccessQuestion() -> Value {
    const LITERAL: D = D::Object(&[("en", D::Text("Allow computer use to read, capture and control this window?")),
("zh", D::Text("允许智能体读取、截图并操作此窗口吗？")),
("ja", D::Text("このウィンドウの読み取り、撮影、操作を許可しますか？")),
("es", D::Text("¿Permitir leer, capturar y controlar esta ventana?")),
("fr", D::Text("Autoriser la lecture, la capture et le contrôle de cette fenêtre ?")),
("de", D::Text("Lesen, Aufnehmen und Steuern dieses Fensters erlauben?")),
("ru", D::Text("Разрешить чтение, снимки и управление этим окном?")),
("pt", D::Text("Permitir ler, capturar e controlar esta janela?"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_launchAccessQuestion() -> Value {
    const LITERAL: D = D::Object(&[("en", D::Text("Allow computer use to launch this entry? Window access is requested separately.")),
("zh", D::Text("允许启动此项吗？窗口访问将单独请求授权。")),
("ja", D::Text("この項目の起動を許可しますか？ウィンドウへのアクセスは別途確認します。")),
("es", D::Text("¿Permitir iniciar esta entrada? El acceso a ventanas se solicita por separado.")),
("fr", D::Text("Autoriser le lancement de cette entrée ? L’accès aux fenêtres sera demandé séparément.")),
("de", D::Text("Diesen Eintrag starten? Fensterzugriff wird separat angefragt.")),
("ru", D::Text("Разрешить запуск? Доступ к окнам запрашивается отдельно.")),
("pt", D::Text("Permitir iniciar esta entrada? O acesso às janelas é solicitado separadamente."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
