// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The title bar and its account chip

/// TitleBar strings.
pub mod title_bar {
    use super::super::{Lang, active, pick};

    pub fn home() -> &'static str {
        pick(&TABLE_HOME, active())
    }

    pub fn home_in(lang: Lang) -> &'static str {
        pick(&TABLE_HOME, lang)
    }

    static TABLE_HOME: [&str; Lang::COUNT] = [
        "主页",          // zh_cn
        "主頁",          // zh_tw
        "ホーム",        // ja_jp
        "홈",            // ko_kr
        "Startseite",    // de_de
        "Accueil",       // fr_fr
        "Inicio",        // es_es
        "Início",        // pt_br
        "Главная",       // ru_ru
        "Ana Sayfa",     // tr_tr
        "Strona główna", // pl_pl
        "Home",          // en_us
    ];

    pub fn multiplayer() -> &'static str {
        pick(&TABLE_MULTIPLAYER, active())
    }

    pub fn multiplayer_in(lang: Lang) -> &'static str {
        pick(&TABLE_MULTIPLAYER, lang)
    }

    static TABLE_MULTIPLAYER: [&str; Lang::COUNT] = [
        "联机",             // zh_cn
        "多人連線",         // zh_tw
        "マルチプレイ",     // ja_jp
        "멀티플레이",       // ko_kr
        "Mehrspieler",      // de_de
        "Multijoueur",      // fr_fr
        "Multijugador",     // es_es
        "Multijogador",     // pt_br
        "Сетевая игра",     // ru_ru
        "Çok oyunculu",     // tr_tr
        "Gra wieloosobowa", // pl_pl
        "Multiplayer",      // en_us
    ];

    pub fn music() -> &'static str {
        pick(&TABLE_MUSIC, active())
    }

    pub fn music_in(lang: Lang) -> &'static str {
        pick(&TABLE_MUSIC, lang)
    }

    static TABLE_MUSIC: [&str; Lang::COUNT] = [
        "音乐",    // zh_cn
        "音樂",    // zh_tw
        "音楽",    // ja_jp
        "음악",    // ko_kr
        "Musik",   // de_de
        "Musique", // fr_fr
        "Música",  // es_es
        "Música",  // pt_br
        "Музыка",  // ru_ru
        "Müzik",   // tr_tr
        "Muzyka",  // pl_pl
        "Music",   // en_us
    ];

    pub fn news() -> &'static str {
        pick(&TABLE_NEWS, active())
    }

    pub fn news_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEWS, lang)
    }

    static TABLE_NEWS: [&str; Lang::COUNT] = [
        "新闻",        // zh_cn
        "新聞",        // zh_tw
        "ニュース",    // ja_jp
        "뉴스",        // ko_kr
        "Neuigkeiten", // de_de
        "Actualités",  // fr_fr
        "Noticias",    // es_es
        "Notícias",    // pt_br
        "Новости",     // ru_ru
        "Haberler",    // tr_tr
        "Nowości",     // pl_pl
        "News",        // en_us
    ];

    pub fn notifications() -> &'static str {
        pick(&TABLE_NOTIFICATIONS, active())
    }

    pub fn notifications_in(lang: Lang) -> &'static str {
        pick(&TABLE_NOTIFICATIONS, lang)
    }

    static TABLE_NOTIFICATIONS: [&str; Lang::COUNT] = [
        "通知",               // zh_cn
        "通知",               // zh_tw
        "通知",               // ja_jp
        "알림",               // ko_kr
        "Benachrichtigungen", // de_de
        "Notifications",      // fr_fr
        "Notificaciones",     // es_es
        "Notificações",       // pt_br
        "Уведомления",        // ru_ru
        "Bildirimler",        // tr_tr
        "Powiadomienia",      // pl_pl
        "Notifications",      // en_us
    ];

    pub fn settings() -> &'static str {
        pick(&TABLE_SETTINGS, active())
    }

    pub fn settings_in(lang: Lang) -> &'static str {
        pick(&TABLE_SETTINGS, lang)
    }

    static TABLE_SETTINGS: [&str; Lang::COUNT] = [
        "设置",          // zh_cn
        "設定",          // zh_tw
        "設定",          // ja_jp
        "설정",          // ko_kr
        "Einstellungen", // de_de
        "Paramètres",    // fr_fr
        "Ajustes",       // es_es
        "Configurações", // pt_br
        "Настройки",     // ru_ru
        "Ayarlar",       // tr_tr
        "Ustawienia",    // pl_pl
        "Settings",      // en_us
    ];

    pub fn action() -> &'static str {
        pick(&TABLE_ACTION, active())
    }

    pub fn action_in(lang: Lang) -> &'static str {
        pick(&TABLE_ACTION, lang)
    }

    static TABLE_ACTION: [&str; Lang::COUNT] = [
        "快速操作",   // zh_cn
        "快速操作",   // zh_tw
        "アクション", // ja_jp
        "작업",       // ko_kr
        "Aktion",     // de_de
        "Action",     // fr_fr
        "Acción",     // es_es
        "Ação",       // pt_br
        "Действие",   // ru_ru
        "Eylem",      // tr_tr
        "Akcja",      // pl_pl
        "Action",     // en_us
    ];
}

/// TitleBarAccountButton strings.
pub mod title_bar_account_button {
    use super::super::{Lang, active, pick};

    pub fn not_logged_in() -> &'static str {
        pick(&TABLE_NOT_LOGGED_IN, active())
    }

    pub fn not_logged_in_in(lang: Lang) -> &'static str {
        pick(&TABLE_NOT_LOGGED_IN, lang)
    }

    static TABLE_NOT_LOGGED_IN: [&str; Lang::COUNT] = [
        "未登录",             // zh_cn
        "尚未登入",           // zh_tw
        "未ログイン",         // ja_jp
        "로그인되지 않음",    // ko_kr
        "Nicht angemeldet",   // de_de
        "Non connecté",       // fr_fr
        "Sesión no iniciada", // es_es
        "Não conectado",      // pt_br
        "Не выполнен вход",   // ru_ru
        "Oturum açılmadı",    // tr_tr
        "Nie zalogowano",     // pl_pl
        "Not logged in",      // en_us
    ];

    pub fn connecting() -> &'static str {
        pick(&TABLE_CONNECTING, active())
    }

    pub fn connecting_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONNECTING, lang)
    }

    static TABLE_CONNECTING: [&str; Lang::COUNT] = [
        "正在连接...",    // zh_cn
        "正在連線...",    // zh_tw
        "接続中...",      // ja_jp
        "연결 중...",     // ko_kr
        "Verbinde...",    // de_de
        "Connexion...",   // fr_fr
        "Conectando...",  // es_es
        "Conectando...",  // pt_br
        "Подключение...", // ru_ru
        "Bağlanıyor...",  // tr_tr
        "Łączenie...",    // pl_pl
        "Connecting...",  // en_us
    ];

    pub fn attempting_to_reconnect() -> &'static str {
        pick(&TABLE_ATTEMPTING_TO_RECONNECT, active())
    }

    pub fn attempting_to_reconnect_in(lang: Lang) -> &'static str {
        pick(&TABLE_ATTEMPTING_TO_RECONNECT, lang)
    }

    static TABLE_ATTEMPTING_TO_RECONNECT: [&str; Lang::COUNT] = [
        "连接中断，将尝试重新连接...",                              // zh_cn
        "連線中斷，將嘗試重新連線...",                              // zh_tw
        "接続が中断されました。再接続を試みます...",                // ja_jp
        "연결이 끊겼습니다. 다시 연결을 시도합니다...",             // ko_kr
        "Verbindung unterbrochen, versuche erneut zu verbinden...", // de_de
        "Connexion interrompue, tentative de reconnexion...",       // fr_fr
        "Conexión interrumpida, intentando reconectar...",          // es_es
        "Conexão interrompida, tentando reconectar...",             // pt_br
        "Соединение прервано, попытка переподключения...",          // ru_ru
        "Bağlantı kesildi, yeniden bağlanmaya çalışılıyor...",      // tr_tr
        "Połączenie przerwane, próba ponownego połączenia...",      // pl_pl
        "Connection interrupted, will try to reconnect...",         // en_us
    ];

    pub fn login_expired() -> &'static str {
        pick(&TABLE_LOGIN_EXPIRED, active())
    }

    pub fn login_expired_in(lang: Lang) -> &'static str {
        pick(&TABLE_LOGIN_EXPIRED, lang)
    }

    static TABLE_LOGIN_EXPIRED: [&str; Lang::COUNT] = [
        "登录已过期，请重新登录",                                       // zh_cn
        "登入已過期，請重新登入",                                       // zh_tw
        "ログインの有効期限が切れました。もう一度ログインしてください", // ja_jp
        "로그인이 만료되었습니다. 다시 로그인하세요",                   // ko_kr
        "Die Anmeldung ist abgelaufen, bitte erneut anmelden",          // de_de
        "La connexion a expiré, veuillez vous reconnecter",             // fr_fr
        "La sesión ha caducado, vuelve a iniciar sesión",               // es_es
        "A sessão expirou, entre novamente",                            // pt_br
        "Сеанс истёк, войдите снова",                                   // ru_ru
        "Oturum süresi doldu, lütfen tekrar giriş yapın",               // tr_tr
        "Sesja wygasła, zaloguj się ponownie",                          // pl_pl
        "Login expired, please sign in again",                          // en_us
    ];
}
