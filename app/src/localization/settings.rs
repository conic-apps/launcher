// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The settings drawer and its eight sections

/// SettingsAbout strings.
pub mod about {
    use super::super::{Lang, active, pick};

    pub fn disclaimer_end() -> &'static str {
        pick(&TABLE_DISCLAIMER_END, active())
    }

    pub fn disclaimer_end_in(lang: Lang) -> &'static str {
        pick(&TABLE_DISCLAIMER_END, lang)
    }

    static TABLE_DISCLAIMER_END: [&str; Lang::COUNT] = [
        "。",                   // zh_cn
        "。",                   // zh_tw
        "に準拠しています。",   // ja_jp
        "을 준수합니다.",       // ko_kr
        " von Mojang Studios.", // de_de
        " de Mojang Studios.",  // fr_fr
        " de Mojang Studios.",  // es_es
        " da Mojang Studios.",  // pt_br
        " Mojang Studios.",     // ru_ru
        "'ne uygundur.",        // tr_tr
        " Mojang Studios.",     // pl_pl
        ".",                    // en_us
    ];

    pub fn disclaimer_link() -> &'static str {
        pick(&TABLE_DISCLAIMER_LINK, active())
    }

    pub fn disclaimer_link_in(lang: Lang) -> &'static str {
        pick(&TABLE_DISCLAIMER_LINK, lang)
    }

    static TABLE_DISCLAIMER_LINK: [&str; Lang::COUNT] = [
        "品牌与资产指南",                             // zh_cn
        "品牌與資產指南",                             // zh_tw
        "ブランドおよびアセットガイドライン",         // ja_jp
        "브랜드 및 에셋 가이드라인",                  // ko_kr
        "Marken- und Asset-Richtlinien",              // de_de
        "consignes de marque et de ressources",       // fr_fr
        "directrices de marca y recursos",            // es_es
        "Diretrizes de Marca e Ativos",               // pt_br
        "правилам использования бренда и материалов", // ru_ru
        "Marka ve Varlık Yönergeleri",                // tr_tr
        "wytycznymi dotyczącymi marki i zasobów",     // pl_pl
        "Brand and Asset Guidelines",                 // en_us
    ];

    pub fn disclaimer() -> &'static str {
        pick(&TABLE_DISCLAIMER, active())
    }

    pub fn disclaimer_in(lang: Lang) -> &'static str {
        pick(&TABLE_DISCLAIMER, lang)
    }

    static TABLE_DISCLAIMER: [&str; Lang::COUNT] = [
        "Conic Launcher 不是官方的 Minecraft 产品，也未获得 Mojang Studios 的批准或关联。\"Minecraft\"是 Mojang AB 的商标，本项目对 Minecraft 品牌的任何使用均符合 Mojang Studios 的", // zh_cn
        "Conic Launcher 不是官方的 Minecraft 產品，也未獲得 Mojang Studios 的批准或關聯。「Minecraft」是 Mojang AB 的商標，本專案對 Minecraft 品牌的任何使用均符合 Mojang Studios 的", // zh_tw
        "Conic Launcher は非公式のMinecraft製品であり、Mojang Studios の承認を受けたものでも提携関係にあるものでもありません。「Minecraft」は Mojang AB の商標です。本プロジェクトにおけるMinecraftブランドのあらゆる使用は、Mojang Studios の", // ja_jp
        "Conic Launcher는 공식 Minecraft 제품이 아니며, Mojang Studios의 승인을 받았거나 제휴 관계에 있지 않습니다. \"Minecraft\"는 Mojang AB의 상표입니다. 이 프로젝트에서 Minecraft 브랜드의 모든 사용은 Mojang Studios ", // ko_kr
        "Conic Launcher ist kein offizielles Minecraft-Produkt und ist nicht von Mojang Studios genehmigt oder mit diesem verbunden. „Minecraft“ ist eine Marke von Mojang AB. Jede Verwendung der Marke Minecraft in diesem Projekt entspricht den ", // de_de
        "Conic Launcher n'est pas un produit officiel Minecraft et n'est ni approuvé ni associé à Mojang Studios. « Minecraft » est une marque déposée de Mojang AB. Toute utilisation de la marque Minecraft dans ce projet est conforme aux ", // fr_fr
        "Conic Launcher no es un producto oficial de Minecraft y no está aprobado ni asociado a Mojang Studios. «Minecraft» es una marca comercial de Mojang AB. Cualquier uso de la marca Minecraft en este proyecto cumple con las ", // es_es
        "O Conic Launcher não é um produto oficial do Minecraft e não é aprovado nem associado à Mojang Studios. \"Minecraft\" é uma marca registrada da Mojang AB. Qualquer uso da marca Minecraft neste projeto está em conformidade com as ", // pt_br
        "Conic Launcher не является официальным продуктом Minecraft, не одобрен им и не связан с Mojang Studios. «Minecraft» является товарным знаком Mojang AB. Любое использование бренда Minecraft в этом проекте соответствует ", // ru_ru
        "Conic Launcher resmi bir Minecraft ürünü değildir ve Mojang Studios tarafından onaylanmamıştır ya da Mojang Studios ile bağı yoktur. \"Minecraft\", Mojang AB'nin ticari markasıdır. Bu projede Minecraft markasının her türlü kullanımı Mojang Studios ", // tr_tr
        "Conic Launcher nie jest oficjalnym produktem Minecraft i nie jest zatwierdzony ani powiązany z Mojang Studios. „Minecraft” jest znakiem towarowym Mojang AB. Każde użycie marki Minecraft w tym projekcie jest zgodne z ", // pl_pl
        "Conic Launcher is not an official Minecraft product and is not approved or associated with Mojang Studios. \"Minecraft\" is a trademark of Mojang AB. Any use of the Minecraft brand in this project complies with the Mojang Studios ", // en_us
    ];

    pub fn credits() -> &'static str {
        pick(&TABLE_CREDITS, active())
    }

    pub fn credits_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREDITS, lang)
    }

    static TABLE_CREDITS: [&str; Lang::COUNT] = [
        "鸣谢",          // zh_cn
        "銘謝",          // zh_tw
        "クレジット",    // ja_jp
        "크레딧",        // ko_kr
        "Danksagungen",  // de_de
        "Crédits",       // fr_fr
        "Créditos",      // es_es
        "Créditos",      // pt_br
        "Благодарности", // ru_ru
        "Hazırlayanlar", // tr_tr
        "Podziękowania", // pl_pl
        "Credits",       // en_us
    ];

    pub fn feedback() -> &'static str {
        pick(&TABLE_FEEDBACK, active())
    }

    pub fn feedback_in(lang: Lang) -> &'static str {
        pick(&TABLE_FEEDBACK, lang)
    }

    static TABLE_FEEDBACK: [&str; Lang::COUNT] = [
        "反馈",           // zh_cn
        "意見回饋",       // zh_tw
        "フィードバック", // ja_jp
        "피드백",         // ko_kr
        "Feedback",       // de_de
        "Commentaires",   // fr_fr
        "Comentarios",    // es_es
        "Feedback",       // pt_br
        "Обратная связь", // ru_ru
        "Geri bildirim",  // tr_tr
        "Opinia",         // pl_pl
        "Feedback",       // en_us
    ];

    pub fn open_a_github_issue_remember_to_upload_launcher_logs_when_reporting_bugs() -> &'static str
    {
        pick(
            &TABLE_OPEN_A_GITHUB_ISSUE_REMEMBER_TO_UPLOAD_LAUNCHER_LOGS_WHEN_REPORTING_BUGS,
            active(),
        )
    }

    pub fn open_a_github_issue_remember_to_upload_launcher_logs_when_reporting_bugs_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_OPEN_A_GITHUB_ISSUE_REMEMBER_TO_UPLOAD_LAUNCHER_LOGS_WHEN_REPORTING_BUGS,
            lang,
        )
    }

    static TABLE_OPEN_A_GITHUB_ISSUE_REMEMBER_TO_UPLOAD_LAUNCHER_LOGS_WHEN_REPORTING_BUGS: [&str;
        Lang::COUNT] = [
        "打开一个 GitHub Issue，如果报告 Bug 记得上传启动器日志", // zh_cn
        "開啟一個 GitHub Issue，如果回報 Bug 記得上傳啟動器日誌", // zh_tw
        "GitHub Issueを開きます。バグを報告する際は、ランチャーのログもアップロードしてください", // ja_jp
        "GitHub Issue를 생성합니다. 버그를 보고할 때는 런처 로그를 함께 첨부해 주세요", // ko_kr
        "Öffnet ein GitHub Issue. Denke daran, beim Melden von Fehlern die Launcher-Logs hochzuladen", // de_de
        "Ouvre un Issue GitHub. Pensez à joindre les journaux du lanceur lorsque vous signalez un bug", // fr_fr
        "Abre un issue de GitHub. Recuerda adjuntar los registros del launcher al informar de errores", // es_es
        "Abre uma issue no GitHub. Lembre-se de enviar os logs do launcher ao relatar bugs", // pt_br
        "Открыть GitHub Issue. При сообщении об ошибке не забудьте приложить логи лаунчера", // ru_ru
        "Bir GitHub Issue açar. Hata bildirirken başlatıcı günlüklerini yüklemeyi unutmayın", // tr_tr
        "Otwiera zgłoszenie (Issue) na GitHubie. Przy zgłaszaniu błędów pamiętaj o dołączeniu logów launchera", // pl_pl
        "Open a GitHub Issue. Remember to upload launcher logs when reporting bugs", // en_us
    ];

    pub fn open_the_launcher_log_folder_please_upload_logs_when_reporting_issues() -> &'static str {
        pick(
            &TABLE_OPEN_THE_LAUNCHER_LOG_FOLDER_PLEASE_UPLOAD_LOGS_WHEN_REPORTING_ISSUES,
            active(),
        )
    }

    pub fn open_the_launcher_log_folder_please_upload_logs_when_reporting_issues_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_OPEN_THE_LAUNCHER_LOG_FOLDER_PLEASE_UPLOAD_LOGS_WHEN_REPORTING_ISSUES,
            lang,
        )
    }

    static TABLE_OPEN_THE_LAUNCHER_LOG_FOLDER_PLEASE_UPLOAD_LOGS_WHEN_REPORTING_ISSUES: [&str;
        Lang::COUNT] = [
        "打开启动器日志文件夹，报告问题时请上传日志", // zh_cn
        "開啟啟動器日誌資料夾，回報問題時請上傳日誌", // zh_tw
        "ランチャーのログフォルダを開きます。問題を報告する際はログを添付してください", // ja_jp
        "런처 로그 폴더를 열어줍니다. 문제를 보고할 때는 로그를 첨부해 주세요", // ko_kr
        "Öffnet den Log-Ordner des Launchers. Bitte hänge Logs an, wenn du Probleme meldest", // de_de
        "Ouvre le dossier des journaux du lanceur. Merci de joindre les journaux lorsque vous signalez un problème", // fr_fr
        "Abre la carpeta de registros del launcher. Adjúntalos al informar de problemas", // es_es
        "Abre a pasta de logs do launcher. Envie os logs ao relatar problemas",           // pt_br
        "Открыть папку с логами лаунчера. Пожалуйста, прикладывайте логи при сообщении о проблемах", // ru_ru
        "Başlatıcı günlük klasörünü açar. Sorun bildirirken lütfen günlükleri yükleyin", // tr_tr
        "Otwiera folder z logami launchera. Przy zgłaszaniu problemów załącz proszę logi", // pl_pl
        "Open the launcher log folder. Please upload logs when reporting issues",        // en_us
    ];

    pub fn submit_feedback() -> &'static str {
        pick(&TABLE_SUBMIT_FEEDBACK, active())
    }

    pub fn submit_feedback_in(lang: Lang) -> &'static str {
        pick(&TABLE_SUBMIT_FEEDBACK, lang)
    }

    static TABLE_SUBMIT_FEEDBACK: [&str; Lang::COUNT] = [
        "提交反馈",               // zh_cn
        "提交意見回饋",           // zh_tw
        "フィードバックを送信",   // ja_jp
        "피드백 보내기",          // ko_kr
        "Feedback senden",        // de_de
        "Envoyer un commentaire", // fr_fr
        "Enviar comentarios",     // es_es
        "Enviar feedback",        // pt_br
        "Отправить отзыв",        // ru_ru
        "Geri bildirim gönder",   // tr_tr
        "Prześlij opinię",        // pl_pl
        "Submit feedback",        // en_us
    ];

    pub fn the_ui_interaction_style_of_conic_launcher_is_inspired_by_osu() -> &'static str {
        pick(
            &TABLE_THE_UI_INTERACTION_STYLE_OF_CONIC_LAUNCHER_IS_INSPIRED_BY_OSU,
            active(),
        )
    }

    pub fn the_ui_interaction_style_of_conic_launcher_is_inspired_by_osu_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_THE_UI_INTERACTION_STYLE_OF_CONIC_LAUNCHER_IS_INSPIRED_BY_OSU,
            lang,
        )
    }

    static TABLE_THE_UI_INTERACTION_STYLE_OF_CONIC_LAUNCHER_IS_INSPIRED_BY_OSU: [&str;
        Lang::COUNT] = [
        "Conic Launcher 使用的用户界面交互风格受 osu! 的启发", // zh_cn
        "Conic Launcher 使用的介面互動風格受到 osu! 的啟發",   // zh_tw
        "Conic Launcher のUIインタラクションスタイルは osu! にインスパイアされています", // ja_jp
        "Conic Launcher의 UI 상호작용 스타일은 osu!에서 영감을 받았습니다", // ko_kr
        "Der UI-Interaktionsstil von Conic Launcher ist von osu! inspiriert", // de_de
        "Le style d'interaction de l'interface de Conic Launcher s'inspire d'osu!", // fr_fr
        "El estilo de interacción de la interfaz de Conic Launcher está inspirado en osu!", // es_es
        "O estilo de interação da interface do Conic Launcher é inspirado em osu!", // pt_br
        "Стиль взаимодействия интерфейса Conic Launcher вдохновлен osu!", // ru_ru
        "Conic Launcher'ın arayüz etkileşim tarzında osu!'dan ilham alınmıştır", // tr_tr
        "Styl interakcji w interfejsie Conic Launcher jest inspirowany grą osu!", // pl_pl
        "The UI interaction style of Conic Launcher is inspired by osu!", // en_us
    ];

    pub fn the_four_built_in_color_schemes_of_conic_launcher_come_from_catppuccin() -> &'static str
    {
        pick(
            &TABLE_THE_FOUR_BUILT_IN_COLOR_SCHEMES_OF_CONIC_LAUNCHER_COME_FROM_CATPPUCCIN,
            active(),
        )
    }

    pub fn the_four_built_in_color_schemes_of_conic_launcher_come_from_catppuccin_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_THE_FOUR_BUILT_IN_COLOR_SCHEMES_OF_CONIC_LAUNCHER_COME_FROM_CATPPUCCIN,
            lang,
        )
    }

    static TABLE_THE_FOUR_BUILT_IN_COLOR_SCHEMES_OF_CONIC_LAUNCHER_COME_FROM_CATPPUCCIN: [&str;
        Lang::COUNT] = [
        "Conic Launcher 的四种内置配色方案来自 Catppuccin", // zh_cn
        "Conic Launcher 的四種內建配色方案來自 Catppuccin", // zh_tw
        "Conic Launcher の4つの内蔵カラースキームは Catppuccin 由来です", // ja_jp
        "Conic Launcher의 네 가지 내장 색 구성표는 Catppuccin에서 가져왔습니다", // ko_kr
        "Die vier integrierten Farbschemata von Conic Launcher stammen aus Catppuccin", // de_de
        "Les quatre thèmes de couleurs intégrés de Conic Launcher proviennent de Catppuccin", // fr_fr
        "Los cuatro esquemas de colores integrados de Conic Launcher provienen de Catppuccin", // es_es
        "Os quatro esquemas de cores integrados do Conic Launcher vêm do Catppuccin", // pt_br
        "Четыре встроенные цветовые схемы Conic Launcher взяты из Catppuccin",        // ru_ru
        "Conic Launcher'ın dört yerleşik renk şeması Catppuccin'den gelmektedir",     // tr_tr
        "Cztery wbudowane schematy kolorów Conic Launcher pochodzą z Catppuccin",     // pl_pl
        "The four built-in color schemes of Conic Launcher come from Catppuccin",     // en_us
    ];

    pub fn view_launcher_logs() -> &'static str {
        pick(&TABLE_VIEW_LAUNCHER_LOGS, active())
    }

    pub fn view_launcher_logs_in(lang: Lang) -> &'static str {
        pick(&TABLE_VIEW_LAUNCHER_LOGS, lang)
    }

    static TABLE_VIEW_LAUNCHER_LOGS: [&str; Lang::COUNT] = [
        "查看启动器日志",                   // zh_cn
        "檢視啟動器日誌",                   // zh_tw
        "ランチャーのログを表示",           // ja_jp
        "런처 로그 보기",                   // ko_kr
        "Launcher-Logs anzeigen",           // de_de
        "Voir les journaux du lanceur",     // fr_fr
        "Ver registros del launcher",       // es_es
        "Ver logs do launcher",             // pt_br
        "Логи лаунчера",                    // ru_ru
        "Başlatıcı günlüklerini görüntüle", // tr_tr
        "Zobacz logi launchera",            // pl_pl
        "View launcher logs",               // en_us
    ];

    pub fn view_source_code() -> &'static str {
        pick(&TABLE_VIEW_SOURCE_CODE, active())
    }

    pub fn view_source_code_in(lang: Lang) -> &'static str {
        pick(&TABLE_VIEW_SOURCE_CODE, lang)
    }

    static TABLE_VIEW_SOURCE_CODE: [&str; Lang::COUNT] = [
        "查看源代码",            // zh_cn
        "檢視原始碼",            // zh_tw
        "ソースコードを見る",    // ja_jp
        "소스 코드 보기",        // ko_kr
        "Quellcode anzeigen",    // de_de
        "Voir le code source",   // fr_fr
        "Ver código fuente",     // es_es
        "Ver código-fonte",      // pt_br
        "Исходный код",          // ru_ru
        "Kaynak kodu görüntüle", // tr_tr
        "Zobacz kod źródłowy",   // pl_pl
        "View source code",      // en_us
    ];

    pub fn view_the_launcher_source_code_on_github() -> &'static str {
        pick(&TABLE_VIEW_THE_LAUNCHER_SOURCE_CODE_ON_GITHUB, active())
    }

    pub fn view_the_launcher_source_code_on_github_in(lang: Lang) -> &'static str {
        pick(&TABLE_VIEW_THE_LAUNCHER_SOURCE_CODE_ON_GITHUB, lang)
    }

    static TABLE_VIEW_THE_LAUNCHER_SOURCE_CODE_ON_GITHUB: [&str; Lang::COUNT] = [
        "在 GitHub 中查看启动器的源代码",                        // zh_cn
        "在 GitHub 中檢視啟動器的原始碼",                        // zh_tw
        "GitHub上でランチャーのソースコードを閲覧します",        // ja_jp
        "GitHub에서 런처의 소스 코드를 확인합니다",              // ko_kr
        "Sieh dir den Quellcode des Launchers auf GitHub an",    // de_de
        "Consultez le code source du lanceur sur GitHub",        // fr_fr
        "Consulta el código fuente del launcher en GitHub",      // es_es
        "Veja o código-fonte do launcher no GitHub",             // pt_br
        "Посмотреть исходный код лаунчера на GitHub",            // ru_ru
        "Başlatıcının kaynak kodunu GitHub üzerinde görüntüler", // tr_tr
        "Wyświetla kod źródłowy launchera na GitHubie",          // pl_pl
        "View the launcher source code on GitHub",               // en_us
    ];

    pub fn open_source_projects() -> &'static str {
        pick(&TABLE_OPEN_SOURCE_PROJECTS, active())
    }

    pub fn open_source_projects_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_SOURCE_PROJECTS, lang)
    }

    static TABLE_OPEN_SOURCE_PROJECTS: [&str; Lang::COUNT] = [
        "开源项目",                          // zh_cn
        "開源專案",                          // zh_tw
        "オープンソースプロジェクト",        // ja_jp
        "오픈 소스 프로젝트",                // ko_kr
        "Open-Source-Projekte",              // de_de
        "Projets open source",               // fr_fr
        "Proyectos de código abierto",       // es_es
        "Projetos de código aberto",         // pt_br
        "Проекты с открытым исходным кодом", // ru_ru
        "Açık kaynak projeler",              // tr_tr
        "Projekty open source",              // pl_pl
        "Open source projects",              // en_us
    ];
}

/// SettingsAccessibility strings.
pub mod accessibility {
    use super::super::{Lang, active, pick};

    pub fn accessibility() -> &'static str {
        pick(&TABLE_ACCESSIBILITY, active())
    }

    pub fn accessibility_in(lang: Lang) -> &'static str {
        pick(&TABLE_ACCESSIBILITY, lang)
    }

    static TABLE_ACCESSIBILITY: [&str; Lang::COUNT] = [
        "辅助功能",                // zh_cn
        "無障礙",                  // zh_tw
        "アクセシビリティ",        // ja_jp
        "접근성",                  // ko_kr
        "Barrierefreiheit",        // de_de
        "Accessibilité",           // fr_fr
        "Accesibilidad",           // es_es
        "Acessibilidade",          // pt_br
        "Специальные возможности", // ru_ru
        "Erişilebilirlik",         // tr_tr
        "Dostępność",              // pl_pl
        "Accessibility",           // en_us
    ];

    pub fn auto_change_game_language() -> &'static str {
        pick(&TABLE_AUTO_CHANGE_GAME_LANGUAGE, active())
    }

    pub fn auto_change_game_language_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUTO_CHANGE_GAME_LANGUAGE, lang)
    }

    static TABLE_AUTO_CHANGE_GAME_LANGUAGE: [&str; Lang::COUNT] = [
        "自动更改游戏语言",                            // zh_cn
        "自動變更遊戲語言",                            // zh_tw
        "ゲーム言語を自動変更",                        // ja_jp
        "게임 언어 자동 변경",                         // ko_kr
        "Spielsprache automatisch ändern",             // de_de
        "Langue du jeu automatique",                   // fr_fr
        "Cambiar automáticamente el idioma del juego", // es_es
        "Alterar idioma do jogo automaticamente",      // pt_br
        "Автосмена языка игры",                        // ru_ru
        "Oyun dilini otomatik değiştir",               // tr_tr
        "Automatyczna zmiana języka gry",              // pl_pl
        "Auto-change game language",                   // en_us
    ];

    pub fn game_update_reminder() -> &'static str {
        pick(&TABLE_GAME_UPDATE_REMINDER, active())
    }

    pub fn game_update_reminder_in(lang: Lang) -> &'static str {
        pick(&TABLE_GAME_UPDATE_REMINDER, lang)
    }

    static TABLE_GAME_UPDATE_REMINDER: [&str; Lang::COUNT] = [
        "游戏更新提醒",                              // zh_cn
        "遊戲更新提醒",                              // zh_tw
        "ゲームの更新通知",                          // ja_jp
        "게임 업데이트 알림",                        // ko_kr
        "Erinnerung an Spielupdates",                // de_de
        "Rappel des mises à jour du jeu",            // fr_fr
        "Recordatorio de actualizaciones del juego", // es_es
        "Lembrete de atualizações do jogo",          // pt_br
        "Напоминание об обновлениях игры",           // ru_ru
        "Oyun güncellemesi hatırlatıcısı",           // tr_tr
        "Przypomnienie o aktualizacjach gry",        // pl_pl
        "Game update reminder",                      // en_us
    ];

    pub fn high_contrast_mode() -> &'static str {
        pick(&TABLE_HIGH_CONTRAST_MODE, active())
    }

    pub fn high_contrast_mode_in(lang: Lang) -> &'static str {
        pick(&TABLE_HIGH_CONTRAST_MODE, lang)
    }

    static TABLE_HIGH_CONTRAST_MODE: [&str; Lang::COUNT] = [
        "高对比度模式",                // zh_cn
        "高對比模式",                  // zh_tw
        "ハイコントラストモード",      // ja_jp
        "고대비 모드",                 // ko_kr
        "Modus mit hohem Kontrast",    // de_de
        "Mode contraste élevé",        // fr_fr
        "Modo de contraste alto",      // es_es
        "Modo de alto contraste",      // pt_br
        "Режим высокой контрастности", // ru_ru
        "Yüksek karşıtlık modu",       // tr_tr
        "Tryb wysokiego kontrastu",    // pl_pl
        "High contrast mode",          // en_us
    ];

    pub fn off() -> &'static str {
        pick(&TABLE_OFF, active())
    }

    pub fn off_in(lang: Lang) -> &'static str {
        pick(&TABLE_OFF, lang)
    }

    static TABLE_OFF: [&str; Lang::COUNT] = [
        "关闭",        // zh_cn
        "關閉",        // zh_tw
        "オフ",        // ja_jp
        "끄기",        // ko_kr
        "Aus",         // de_de
        "Désactivé",   // fr_fr
        "Desactivado", // es_es
        "Desativado",  // pt_br
        "Выкл.",       // ru_ru
        "Kapalı",      // tr_tr
        "Wyłączone",   // pl_pl
        "Off",         // en_us
    ];

    pub fn release() -> &'static str {
        pick(&TABLE_RELEASE, active())
    }

    pub fn release_in(lang: Lang) -> &'static str {
        pick(&TABLE_RELEASE, lang)
    }

    static TABLE_RELEASE: [&str; Lang::COUNT] = [
        "正式版",         // zh_cn
        "正式版",         // zh_tw
        "正式版",         // ja_jp
        "정식 버전",      // ko_kr
        "Release",        // de_de
        "Version finale", // fr_fr
        "Versión final",  // es_es
        "Versão final",   // pt_br
        "Релиз",          // ru_ru
        "Sürüm",          // tr_tr
        "Wydanie",        // pl_pl
        "Release",        // en_us
    ];

    pub fn release_and_snapshots() -> &'static str {
        pick(&TABLE_RELEASE_AND_SNAPSHOTS, active())
    }

    pub fn release_and_snapshots_in(lang: Lang) -> &'static str {
        pick(&TABLE_RELEASE_AND_SNAPSHOTS, lang)
    }

    static TABLE_RELEASE_AND_SNAPSHOTS: [&str; Lang::COUNT] = [
        "正式版和快照版",                   // zh_cn
        "正式版和快照版",                   // zh_tw
        "正式版とスナップショット",         // ja_jp
        "정식 버전 및 스냅샷",              // ko_kr
        "Release und Snapshots",            // de_de
        "Versions finales et snapshots",    // fr_fr
        "Versiones finales e instantáneas", // es_es
        "Versões finais e snapshots",       // pt_br
        "Релизы и снапшоты",                // ru_ru
        "Sürümler ve anlık görüntüler",     // tr_tr
        "Wydania i snapshoty",              // pl_pl
        "Release and snapshots",            // en_us
    ];

    pub fn set_the_game_language_to_your_launcher_language_on_first_launch() -> &'static str {
        pick(
            &TABLE_SET_THE_GAME_LANGUAGE_TO_YOUR_LAUNCHER_LANGUAGE_ON_FIRST_LAUNCH,
            active(),
        )
    }

    pub fn set_the_game_language_to_your_launcher_language_on_first_launch_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_SET_THE_GAME_LANGUAGE_TO_YOUR_LAUNCHER_LANGUAGE_ON_FIRST_LAUNCH,
            lang,
        )
    }

    static TABLE_SET_THE_GAME_LANGUAGE_TO_YOUR_LAUNCHER_LANGUAGE_ON_FIRST_LAUNCH: [&str;
        Lang::COUNT] = [
        "在首次启动游戏时将游戏语言设置为你的启动器语言", // zh_cn
        "首次啟動遊戲時將遊戲語言設為你的啟動器語言",     // zh_tw
        "初回起動時に、ゲームの言語をランチャーの言語に合わせます", // ja_jp
        "첫 실행 시 게임 언어를 런처 언어와 동일하게 설정합니다", // ko_kr
        "Setzt die Spielsprache beim ersten Start auf die Sprache des Launchers", // de_de
        "Définit la langue du jeu sur celle du lanceur au premier lancement", // fr_fr
        "Establece el idioma del juego igual al del launcher en el primer inicio", // es_es
        "Define o idioma do jogo conforme o idioma do launcher na primeira inicialização", // pt_br
        "Устанавливать язык игры равным языку лаунчера при первом запуске", // ru_ru
        "İlk açılışta oyun dilini başlatıcı dilinize ayarlar", // tr_tr
        "Ustawia język gry na język launchera przy pierwszym uruchomieniu", // pl_pl
        "Set the game language to your launcher language on first launch", // en_us
    ];
}

/// SettingsAppearance strings.
pub mod appearance {
    use super::super::{Lang, active, pick};

    pub fn n_3d_background_camera_movement() -> &'static str {
        pick(&TABLE_N_3D_BACKGROUND_CAMERA_MOVEMENT, active())
    }

    pub fn n_3d_background_camera_movement_in(lang: Lang) -> &'static str {
        pick(&TABLE_N_3D_BACKGROUND_CAMERA_MOVEMENT, lang)
    }

    static TABLE_N_3D_BACKGROUND_CAMERA_MOVEMENT: [&str; Lang::COUNT] = [
        "立体背景摄像机移动",                    // zh_cn
        "3D 背景運鏡",                           // zh_tw
        "3D背景のカメラ移動",                    // ja_jp
        "3D 배경 카메라 이동",                   // ko_kr
        "3D-Kamerabewegung des Hintergrunds",    // de_de
        "Mouvement 3D de la caméra du fond",     // fr_fr
        "Movimiento de cámara 3D del fondo",     // es_es
        "Movimentação de câmera do fundo em 3D", // pt_br
        "Движение камеры 3D-фона",               // ru_ru
        "3D arka plan kamera hareketi",          // tr_tr
        "Ruch kamery tła 3D",                    // pl_pl
        "3D background camera movement",         // en_us
    ];

    pub fn background_dim() -> &'static str {
        pick(&TABLE_BACKGROUND_DIM, active())
    }

    pub fn background_dim_in(lang: Lang) -> &'static str {
        pick(&TABLE_BACKGROUND_DIM, lang)
    }

    static TABLE_BACKGROUND_DIM: [&str; Lang::COUNT] = [
        "背景暗化",                          // zh_cn
        "背景暗化",                          // zh_tw
        "背景を暗く",                        // ja_jp
        "배경 어둡게",                       // ko_kr
        "Hintergrund abdunkeln",             // de_de
        "Assombrissement de l'arrière-plan", // fr_fr
        "Oscurecimiento del fondo",          // es_es
        "Escurecimento do plano de fundo",   // pt_br
        "Затемнение фона",                   // ru_ru
        "Arka planı karartma",               // tr_tr
        "Przyciemnienie tła",                // pl_pl
        "Background dim",                    // en_us
    ];

    pub fn background_image() -> &'static str {
        pick(&TABLE_BACKGROUND_IMAGE, active())
    }

    pub fn background_image_in(lang: Lang) -> &'static str {
        pick(&TABLE_BACKGROUND_IMAGE, lang)
    }

    static TABLE_BACKGROUND_IMAGE: [&str; Lang::COUNT] = [
        "背景图像",            // zh_cn
        "背景圖片",            // zh_tw
        "背景画像",            // ja_jp
        "배경 이미지",         // ko_kr
        "Hintergrundbild",     // de_de
        "Image de fond",       // fr_fr
        "Imagen de fondo",     // es_es
        "Imagem de fundo",     // pt_br
        "Фоновое изображение", // ru_ru
        "Arka plan resmi",     // tr_tr
        "Obraz tła",           // pl_pl
        "Background image",    // en_us
    ];

    pub fn background_image_follows_mouse() -> &'static str {
        pick(&TABLE_BACKGROUND_IMAGE_FOLLOWS_MOUSE, active())
    }

    pub fn background_image_follows_mouse_in(lang: Lang) -> &'static str {
        pick(&TABLE_BACKGROUND_IMAGE_FOLLOWS_MOUSE, lang)
    }

    static TABLE_BACKGROUND_IMAGE_FOLLOWS_MOUSE: [&str; Lang::COUNT] = [
        "背景图像跟随鼠标移动",                 // zh_cn
        "背景圖像跟隨滑鼠移動",                 // zh_tw
        "背景画像がマウスに追従する",           // ja_jp
        "배경 이미지가 마우스를 따라감",        // ko_kr
        "Hintergrundbild folgt der Maus",       // de_de
        "L'image de fond suit la souris",       // fr_fr
        "La imagen de fondo sigue al ratón",    // es_es
        "A imagem de fundo segue o mouse",      // pt_br
        "Фоновое изображение следует за мышью", // ru_ru
        "Arka plan görseli fareyi izler",       // tr_tr
        "Obraz tła podąża za myszą",            // pl_pl
        "Background image follows mouse",       // en_us
    ];

    pub fn custom_background_image() -> &'static str {
        pick(&TABLE_CUSTOM_BACKGROUND_IMAGE, active())
    }

    pub fn custom_background_image_in(lang: Lang) -> &'static str {
        pick(&TABLE_CUSTOM_BACKGROUND_IMAGE, lang)
    }

    static TABLE_CUSTOM_BACKGROUND_IMAGE: [&str; Lang::COUNT] = [
        "自定义背景图像",                // zh_cn
        "自訂背景圖片",                  // zh_tw
        "カスタム背景画像",              // ja_jp
        "사용자 지정 배경 이미지",       // ko_kr
        "Eigenes Hintergrundbild",       // de_de
        "Image de fond personnalisée",   // fr_fr
        "Imagen de fondo personalizada", // es_es
        "Imagem de fundo personalizada", // pt_br
        "Свое фоновое изображение",      // ru_ru
        "Özel arka plan resmi",          // tr_tr
        "Niestandardowy obraz tła",      // pl_pl
        "Custom background image",       // en_us
    ];

    pub fn follow_system_dark_mode() -> &'static str {
        pick(&TABLE_FOLLOW_SYSTEM_DARK_MODE, active())
    }

    pub fn follow_system_dark_mode_in(lang: Lang) -> &'static str {
        pick(&TABLE_FOLLOW_SYSTEM_DARK_MODE, lang)
    }

    static TABLE_FOLLOW_SYSTEM_DARK_MODE: [&str; Lang::COUNT] = [
        "跟随系统深色设置",                   // zh_cn
        "跟隨系統深色模式",                   // zh_tw
        "システムのダークモードに従う",       // ja_jp
        "시스템 다크 모드 따르기",            // ko_kr
        "Dunkelmodus des Systems übernehmen", // de_de
        "Suivre le mode sombre du système",   // fr_fr
        "Seguir el modo oscuro del sistema",  // es_es
        "Seguir modo escuro do sistema",      // pt_br
        "Следовать темной теме системы",      // ru_ru
        "Sistem karanlık modunu takip et",    // tr_tr
        "Zgodnie z ciemnym motywem systemu",  // pl_pl
        "Follow system dark mode",            // en_us
    ];

    pub fn remove_image() -> &'static str {
        pick(&TABLE_REMOVE_IMAGE, active())
    }

    pub fn remove_image_in(lang: Lang) -> &'static str {
        pick(&TABLE_REMOVE_IMAGE, lang)
    }

    static TABLE_REMOVE_IMAGE: [&str; Lang::COUNT] = [
        "移除图像",            // zh_cn
        "移除圖片",            // zh_tw
        "画像を削除",          // ja_jp
        "이미지 제거",         // ko_kr
        "Bild entfernen",      // de_de
        "Supprimer l'image",   // fr_fr
        "Eliminar imagen",     // es_es
        "Remover imagem",      // pt_br
        "Удалить изображение", // ru_ru
        "Resmi kaldır",        // tr_tr
        "Usuń obraz",          // pl_pl
        "Remove image",        // en_us
    ];

    pub fn theme() -> &'static str {
        pick(&TABLE_THEME, active())
    }

    pub fn theme_in(lang: Lang) -> &'static str {
        pick(&TABLE_THEME, lang)
    }

    static TABLE_THEME: [&str; Lang::COUNT] = [
        "调色板",             // zh_cn
        "調色盤",             // zh_tw
        "パレット",           // ja_jp
        "색 구성표",          // ko_kr
        "Farbschema",         // de_de
        "Palette",            // fr_fr
        "Esquema de colores", // es_es
        "Paleta de cores",    // pt_br
        "Цветовая схема",     // ru_ru
        "Renk şeması",        // tr_tr
        "Paleta",             // pl_pl
        "Theme",              // en_us
    ];

    pub fn uses_latte_when_the_system_is_set_to_light_mode_otherwise_uses_mocha() -> &'static str {
        pick(
            &TABLE_USES_LATTE_WHEN_THE_SYSTEM_IS_SET_TO_LIGHT_MODE_OTHERWISE_USES_MOCHA,
            active(),
        )
    }

    pub fn uses_latte_when_the_system_is_set_to_light_mode_otherwise_uses_mocha_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_USES_LATTE_WHEN_THE_SYSTEM_IS_SET_TO_LIGHT_MODE_OTHERWISE_USES_MOCHA,
            lang,
        )
    }

    static TABLE_USES_LATTE_WHEN_THE_SYSTEM_IS_SET_TO_LIGHT_MODE_OTHERWISE_USES_MOCHA: [&str;
        Lang::COUNT] = [
        "如果系统设置中设置为浅色，则使用 Latte ，否则使用 Mocha", // zh_cn
        "系統設定為淺色模式時使用 Latte ，否則使用 Mocha",         // zh_tw
        "システムがライトモードの場合は Latte、それ以外の場合は Mocha を使用します", // ja_jp
        "시스템이 라이트 모드일 때는 Latte를, 그 외에는 Mocha를 사용합니다", // ko_kr
        "Verwendet Latte, wenn das System im Hellmodus ist, andernfalls Mocha", // de_de
        "Utilise Latte lorsque le système est en mode clair, sinon Mocha", // fr_fr
        "Usa Latte cuando el sistema esté en modo claro y Mocha en caso contrario", // es_es
        "Usa Latte quando o sistema estiver em modo claro; caso contrário, usa Mocha", // pt_br
        "Используется Latte при светлой теме системы, в противном случае — Mocha", // ru_ru
        "Sistem açık moddayken Latte kullanır, aksi halde Mocha kullanır", // tr_tr
        "W jasnym trybie systemu używa motywu Latte, w przeciwnym razie Mocha", // pl_pl
        "Uses Latte when the system is set to light mode, otherwise uses Mocha", // en_us
    ];

    pub fn when_disabled_the_camera_stops_moving_forward_and_the_background_stops_updating_after_rendering_completely_eliminating_background_overhead()
    -> &'static str {
        pick(&TABLE_WHEN_DISABLED_THE_CAMERA_STOPS_MOVING_FORWARD_AND_THE_BACKGROUND_STOPS_UPDATING_AFTER_RENDERING_COMPLETELY_ELIMINATING_BACKGROUND_OVERHEAD, active())
    }

    pub fn when_disabled_the_camera_stops_moving_forward_and_the_background_stops_updating_after_rendering_completely_eliminating_background_overhead_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_WHEN_DISABLED_THE_CAMERA_STOPS_MOVING_FORWARD_AND_THE_BACKGROUND_STOPS_UPDATING_AFTER_RENDERING_COMPLETELY_ELIMINATING_BACKGROUND_OVERHEAD, lang)
    }

    static TABLE_WHEN_DISABLED_THE_CAMERA_STOPS_MOVING_FORWARD_AND_THE_BACKGROUND_STOPS_UPDATING_AFTER_RENDERING_COMPLETELY_ELIMINATING_BACKGROUND_OVERHEAD: [&str; Lang::COUNT] = [
        "关闭后摄像机停止向前移动，背景渲染完成后不再更新，以完全关闭背景开销", // zh_cn
        "關閉後鏡頭停止向前移動，背景渲染完成後不再更新，以完全關閉背景開銷", // zh_tw
        "無効にすると、描画完了後にカメラの前進と背景の更新が停止し、背景の処理負荷を完全になくします", // ja_jp
        "비활성화하면 렌더링 후 카메라가 앞으로 이동을 멈추고 배경 업데이트도 중단되어, 배경 오버헤드를 완전히 없앱니다", // ko_kr
        "Wenn deaktiviert, stoppt die Kamerabewegung nach vorn und der Hintergrund aktualisiert sich nach dem Rendern nicht mehr – der Aufwand für den Hintergrund entfällt vollständig", // de_de
        "Lorsqu'il est désactivé, la caméra cesse d'avancer et le fond cesse d'être mis à jour après le rendu, éliminant totalement la charge liée au fond", // fr_fr
        "Si se desactiva, la cámara deja de avanzar y el fondo deja de actualizarse después del renderizado, eliminando por completo la sobrecarga del fondo", // es_es
        "Quando desativado, a câmera para de avançar e o fundo para de ser atualizado após a renderização, eliminando completamente o custo do fundo", // pt_br
        "Если отключено, камера перестает двигаться вперед, а фон перестает обновляться после рендеринга, полностью убирая нагрузку от фона", // ru_ru
        "Devre dışı bırakıldığında, kamera ileri doğru hareket etmeyi bırakır ve arka plan işlemeden sonra güncellenmeyi durdurur; böylece arka plan yükü tamamen ortadan kalkar", // tr_tr
        "Po wyłączeniu kamera przestaje przesuwać się do przodu, a tło po wyrenderowaniu przestaje się aktualizować, co całkowicie eliminuje narzut wydajnościowy tła", // pl_pl
        "When disabled, the camera stops moving forward and the background stops updating after rendering, completely eliminating background overhead", // en_us
    ];
}

/// SettingsAudio strings.
pub mod audio {
    use super::super::{Lang, active, pick};

    pub fn background_music() -> &'static str {
        pick(&TABLE_BACKGROUND_MUSIC, active())
    }

    pub fn background_music_in(lang: Lang) -> &'static str {
        pick(&TABLE_BACKGROUND_MUSIC, lang)
    }

    static TABLE_BACKGROUND_MUSIC: [&str; Lang::COUNT] = [
        "背景音乐",         // zh_cn
        "背景音樂",         // zh_tw
        "BGM",              // ja_jp
        "배경 음악",        // ko_kr
        "Hintergrundmusik", // de_de
        "Musique de fond",  // fr_fr
        "Música de fondo",  // es_es
        "Música de fundo",  // pt_br
        "Фоновая музыка",   // ru_ru
        "Arka plan müziği", // tr_tr
        "Muzyka w tle",     // pl_pl
        "Background music", // en_us
    ];

    pub fn enable_background_music() -> &'static str {
        pick(&TABLE_ENABLE_BACKGROUND_MUSIC, active())
    }

    pub fn enable_background_music_in(lang: Lang) -> &'static str {
        pick(&TABLE_ENABLE_BACKGROUND_MUSIC, lang)
    }

    static TABLE_ENABLE_BACKGROUND_MUSIC: [&str; Lang::COUNT] = [
        "启用背景音乐",                   // zh_cn
        "啟用背景音樂",                   // zh_tw
        "BGMを有効にする",                // ja_jp
        "배경 음악 사용",                 // ko_kr
        "Hintergrundmusik aktivieren",    // de_de
        "Activer la musique de fond",     // fr_fr
        "Activar música de fondo",        // es_es
        "Ativar música de fundo",         // pt_br
        "Включить фоновую музыку",        // ru_ru
        "Arka plan müziğini etkinleştir", // tr_tr
        "Włącz muzykę w tle",             // pl_pl
        "Enable background music",        // en_us
    ];

    pub fn master_volume() -> &'static str {
        pick(&TABLE_MASTER_VOLUME, active())
    }

    pub fn master_volume_in(lang: Lang) -> &'static str {
        pick(&TABLE_MASTER_VOLUME, lang)
    }

    static TABLE_MASTER_VOLUME: [&str; Lang::COUNT] = [
        "主音量",            // zh_cn
        "主音量",            // zh_tw
        "マスター音量",      // ja_jp
        "마스터 음량",       // ko_kr
        "Gesamtlautstärke",  // de_de
        "Volume général",    // fr_fr
        "Volumen principal", // es_es
        "Volume principal",  // pt_br
        "Общая громкость",   // ru_ru
        "Ana ses düzeyi",    // tr_tr
        "Głośność główna",   // pl_pl
        "Master volume",     // en_us
    ];

    pub fn master_volume_window_inactive() -> &'static str {
        pick(&TABLE_MASTER_VOLUME_WINDOW_INACTIVE, active())
    }

    pub fn master_volume_window_inactive_in(lang: Lang) -> &'static str {
        pick(&TABLE_MASTER_VOLUME_WINDOW_INACTIVE, lang)
    }

    static TABLE_MASTER_VOLUME_WINDOW_INACTIVE: [&str; Lang::COUNT] = [
        "主音量（窗口未激活时）",                         // zh_cn
        "主音量（視窗未啟用時）",                         // zh_tw
        "マスター音量（ウィンドウが非アクティブのとき）", // ja_jp
        "마스터 음량 (창이 비활성일 때)",                 // ko_kr
        "Gesamtlautstärke (Fenster inaktiv)",             // de_de
        "Volume général (fenêtre inactive)",              // fr_fr
        "Volumen principal (ventana inactiva)",           // es_es
        "Volume principal (janela inativa)",              // pt_br
        "Общая громкость (окно неактивно)",               // ru_ru
        "Ana ses düzeyi (pencere etkin değil)",           // tr_tr
        "Głośność główna (okno nieaktywne)",              // pl_pl
        "Master volume (window inactive)",                // en_us
    ];

    pub fn open_music_folder() -> &'static str {
        pick(&TABLE_OPEN_MUSIC_FOLDER, active())
    }

    pub fn open_music_folder_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_MUSIC_FOLDER, lang)
    }

    static TABLE_OPEN_MUSIC_FOLDER: [&str; Lang::COUNT] = [
        "打开音乐文件夹",               // zh_cn
        "開啟音樂資料夾",               // zh_tw
        "音楽フォルダを開く",           // ja_jp
        "음악 폴더 열기",               // ko_kr
        "Musikordner öffnen",           // de_de
        "Ouvrir le dossier de musique", // fr_fr
        "Abrir carpeta de música",      // es_es
        "Abrir pasta de músicas",       // pt_br
        "Открыть папку с музыкой",      // ru_ru
        "Müzik klasörünü aç",           // tr_tr
        "Otwórz folder z muzyką",       // pl_pl
        "Open music folder",            // en_us
    ];

    pub fn pause_on_game_launch() -> &'static str {
        pick(&TABLE_PAUSE_ON_GAME_LAUNCH, active())
    }

    pub fn pause_on_game_launch_in(lang: Lang) -> &'static str {
        pick(&TABLE_PAUSE_ON_GAME_LAUNCH, lang)
    }

    static TABLE_PAUSE_ON_GAME_LAUNCH: [&str; Lang::COUNT] = [
        "启动游戏后暂停播放",              // zh_cn
        "啟動遊戲後暫停播放",              // zh_tw
        "ゲーム起動時に一時停止",          // ja_jp
        "게임 실행 시 일시정지",           // ko_kr
        "Bei Spielstart pausieren",        // de_de
        "Pause au lancement du jeu",       // fr_fr
        "Pausar al iniciar el juego",      // es_es
        "Pausar ao iniciar o jogo",        // pt_br
        "Пауза при запуске игры",          // ru_ru
        "Oyun başlarken duraklat",         // tr_tr
        "Wstrzymaj przy uruchomieniu gry", // pl_pl
        "Pause on game launch",            // en_us
    ];

    pub fn place_the_music_you_want_to_play_in_this_folder() -> &'static str {
        pick(
            &TABLE_PLACE_THE_MUSIC_YOU_WANT_TO_PLAY_IN_THIS_FOLDER,
            active(),
        )
    }

    pub fn place_the_music_you_want_to_play_in_this_folder_in(lang: Lang) -> &'static str {
        pick(&TABLE_PLACE_THE_MUSIC_YOU_WANT_TO_PLAY_IN_THIS_FOLDER, lang)
    }

    static TABLE_PLACE_THE_MUSIC_YOU_WANT_TO_PLAY_IN_THIS_FOLDER: [&str; Lang::COUNT] = [
        "将你想播放的音乐放入此文件夹。",                   // zh_cn
        "將你想播放的音樂放入此資料夾。",                   // zh_tw
        "再生したい音楽をこのフォルダに配置してください。", // ja_jp
        "재생할 음악을 이 폴더에 넣어주세요.",              // ko_kr
        "Lege die Musik, die abgespielt werden soll, in diesem Ordner ab.", // de_de
        "Placez la musique que vous souhaitez écouter dans ce dossier.", // fr_fr
        "Coloca en esta carpeta la música que quieras reproducir.", // es_es
        "Coloque as músicas que deseja ouvir nesta pasta.", // pt_br
        "Поместите музыку, которую хотите слушать, в эту папку.", // ru_ru
        "Çalmasını istediğiniz müzikleri bu klasöre yerleştirin.", // tr_tr
        "Umieść muzykę, którą chcesz odtwarzać, w tym folderze.", // pl_pl
        "Place the music you want to play in this folder.", // en_us
    ];

    pub fn resume_on_start() -> &'static str {
        pick(&TABLE_RESUME_ON_START, active())
    }

    pub fn resume_on_start_in(lang: Lang) -> &'static str {
        pick(&TABLE_RESUME_ON_START, lang)
    }

    static TABLE_RESUME_ON_START: [&str; Lang::COUNT] = [
        "启动时继续播放",           // zh_cn
        "啟動時繼續播放",           // zh_tw
        "起動時に再生を再開",       // ja_jp
        "시작 시 이어서 재생",      // ko_kr
        "Beim Start fortsetzen",    // de_de
        "Reprendre au démarrage",   // fr_fr
        "Reanudar al iniciar",      // es_es
        "Retomar ao iniciar",       // pt_br
        "Возобновлять при запуске", // ru_ru
        "Başlangıçta devam et",     // tr_tr
        "Wznów przy starcie",       // pl_pl
        "Resume on start",          // en_us
    ];

    pub fn show_background_music_animation() -> &'static str {
        pick(&TABLE_SHOW_BACKGROUND_MUSIC_ANIMATION, active())
    }

    pub fn show_background_music_animation_in(lang: Lang) -> &'static str {
        pick(&TABLE_SHOW_BACKGROUND_MUSIC_ANIMATION, lang)
    }

    static TABLE_SHOW_BACKGROUND_MUSIC_ANIMATION: [&str; Lang::COUNT] = [
        "显示背景音乐动效",                           // zh_cn
        "顯示背景音樂動效",                           // zh_tw
        "背景音楽のアニメーションを表示する",         // ja_jp
        "배경 음악 애니메이션 표시",                  // ko_kr
        "Animation der Hintergrundmusik anzeigen",    // de_de
        "Afficher l'animation de la musique de fond", // fr_fr
        "Mostrar la animación de la música de fondo", // es_es
        "Mostrar a animação da música de fundo",      // pt_br
        "Показывать анимацию фоновой музыки",         // ru_ru
        "Arka plan müziği animasyonunu göster",       // tr_tr
        "Pokazuj animację muzyki w tle",              // pl_pl
        "Show background music animation",            // en_us
    ];

    pub fn volume() -> &'static str {
        pick(&TABLE_VOLUME, active())
    }

    pub fn volume_in(lang: Lang) -> &'static str {
        pick(&TABLE_VOLUME, lang)
    }

    static TABLE_VOLUME: [&str; Lang::COUNT] = [
        "音量",       // zh_cn
        "音量",       // zh_tw
        "音量",       // ja_jp
        "음량",       // ko_kr
        "Lautstärke", // de_de
        "Volume",     // fr_fr
        "Volumen",    // es_es
        "Volume",     // pt_br
        "Громкость",  // ru_ru
        "Ses düzeyi", // tr_tr
        "Głośność",   // pl_pl
        "Volume",     // en_us
    ];
}

/// SettingsDownload strings.
pub mod download {
    use super::super::{Lang, active, pick};

    pub fn concurrent_downloads() -> &'static str {
        pick(&TABLE_CONCURRENT_DOWNLOADS, active())
    }

    pub fn concurrent_downloads_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONCURRENT_DOWNLOADS, lang)
    }

    static TABLE_CONCURRENT_DOWNLOADS: [&str; Lang::COUNT] = [
        "并发下载",                   // zh_cn
        "並發下載",                   // zh_tw
        "同時ダウンロード",           // ja_jp
        "동시 다운로드",              // ko_kr
        "Parallele Downloads",        // de_de
        "Téléchargements simultanés", // fr_fr
        "Descargas simultáneas",      // es_es
        "Downloads simultâneos",      // pt_br
        "Параллельные загрузки",      // ru_ru
        "Eşzamanlı indirmeler",       // tr_tr
        "Równoczesne pobierania",     // pl_pl
        "Concurrent downloads",       // en_us
    ];

    pub fn download_options() -> &'static str {
        pick(&TABLE_DOWNLOAD_OPTIONS, active())
    }

    pub fn download_options_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOAD_OPTIONS, lang)
    }

    static TABLE_DOWNLOAD_OPTIONS: [&str; Lang::COUNT] = [
        "下载选项",                  // zh_cn
        "下載選項",                  // zh_tw
        "ダウンロード設定",          // ja_jp
        "다운로드 설정",             // ko_kr
        "Download-Optionen",         // de_de
        "Options de téléchargement", // fr_fr
        "Opciones de descarga",      // es_es
        "Opções de download",        // pt_br
        "Параметры загрузки",        // ru_ru
        "İndirme seçenekleri",       // tr_tr
        "Opcje pobierania",          // pl_pl
        "Download options",          // en_us
    ];

    pub fn max_download_speed() -> &'static str {
        pick(&TABLE_MAX_DOWNLOAD_SPEED, active())
    }

    pub fn max_download_speed_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAX_DOWNLOAD_SPEED, lang)
    }

    static TABLE_MAX_DOWNLOAD_SPEED: [&str; Lang::COUNT] = [
        "最大下载速度",                       // zh_cn
        "最大下載速度",                       // zh_tw
        "最大ダウンロード速度",               // ja_jp
        "최대 다운로드 속도",                 // ko_kr
        "Maximale Downloadgeschwindigkeit",   // de_de
        "Vitesse de téléchargement maximale", // fr_fr
        "Velocidad máxima de descarga",       // es_es
        "Velocidade máxima de download",      // pt_br
        "Максимальная скорость загрузки",     // ru_ru
        "En fazla indirme hızı",              // tr_tr
        "Maksymalna prędkość pobierania",     // pl_pl
        "Max download speed",                 // en_us
    ];

    pub fn proxy() -> &'static str {
        pick(&TABLE_PROXY, active())
    }

    pub fn proxy_in(lang: Lang) -> &'static str {
        pick(&TABLE_PROXY, lang)
    }

    static TABLE_PROXY: [&str; Lang::COUNT] = [
        "代理",       // zh_cn
        "代理伺服器", // zh_tw
        "プロキシ",   // ja_jp
        "프록시",     // ko_kr
        "Proxy",      // de_de
        "Proxy",      // fr_fr
        "Proxy",      // es_es
        "Proxy",      // pt_br
        "Прокси",     // ru_ru
        "Proxy",      // tr_tr
        "Proxy",      // pl_pl
        "Proxy",      // en_us
    ];

    pub fn unlimited() -> &'static str {
        pick(&TABLE_UNLIMITED, active())
    }

    pub fn unlimited_in(lang: Lang) -> &'static str {
        pick(&TABLE_UNLIMITED, lang)
    }

    static TABLE_UNLIMITED: [&str; Lang::COUNT] = [
        "不限速",          // zh_cn
        "不限速",          // zh_tw
        "無制限",          // ja_jp
        "무제한",          // ko_kr
        "Unbegrenzt",      // de_de
        "Illimité",        // fr_fr
        "Sin límite",      // es_es
        "Sem limite",      // pt_br
        "Без ограничений", // ru_ru
        "Sınırsız",        // tr_tr
        "Bez limitu",      // pl_pl
        "Unlimited",       // en_us
    ];

    pub fn use_system_proxy_requires_app_restart() -> &'static str {
        pick(&TABLE_USE_SYSTEM_PROXY_REQUIRES_APP_RESTART, active())
    }

    pub fn use_system_proxy_requires_app_restart_in(lang: Lang) -> &'static str {
        pick(&TABLE_USE_SYSTEM_PROXY_REQUIRES_APP_RESTART, lang)
    }

    static TABLE_USE_SYSTEM_PROXY_REQUIRES_APP_RESTART: [&str; Lang::COUNT] = [
        "使用系统代理（重启应用后生效）",                           // zh_cn
        "使用系統代理伺服器（重新啟動應用程式後生效）",             // zh_tw
        "システムプロキシを使用します（アプリの再起動が必要です）", // ja_jp
        "시스템 프록시 사용 (앱 재시작 필요)",                      // ko_kr
        "Systemproxy verwenden (erfordert einen Neustart der App)", // de_de
        "Utilise le proxy système (redémarrage de l'application requis)", // fr_fr
        "Usar el proxy del sistema (requiere reiniciar la aplicación)", // es_es
        "Usar proxy do sistema (requer reiniciar o aplicativo)",    // pt_br
        "Использовать системный прокси (требуется перезапуск приложения)", // ru_ru
        "Sistem proxy'sini kullan (uygulamanın yeniden başlatılması gerekir)", // tr_tr
        "Używa systemowego proxy (wymaga ponownego uruchomienia aplikacji)", // pl_pl
        "Use system proxy (requires app restart)",                  // en_us
    ];
}

/// SettingsGame strings.
pub mod game {
    use super::super::{Lang, active, pick};

    pub fn added_at_the_beginning_of_the_launch_command() -> &'static str {
        pick(
            &TABLE_ADDED_AT_THE_BEGINNING_OF_THE_LAUNCH_COMMAND,
            active(),
        )
    }

    pub fn added_at_the_beginning_of_the_launch_command_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADDED_AT_THE_BEGINNING_OF_THE_LAUNCH_COMMAND, lang)
    }

    static TABLE_ADDED_AT_THE_BEGINNING_OF_THE_LAUNCH_COMMAND: [&str; Lang::COUNT] = [
        "将会添加至启动命令的开头",                         // zh_cn
        "將會新增至啟動命令的開頭",                         // zh_tw
        "起動コマンドの先頭に追加されます",                 // ja_jp
        "실행 명령 맨 앞에 추가됩니다",                     // ko_kr
        "Wird an den Anfang des Startbefehls eingefügt",    // de_de
        "Placée au début de la commande de lancement",      // fr_fr
        "Se añade al principio del comando de inicio",      // es_es
        "Adicionado ao início do comando de inicialização", // pt_br
        "Добавляется в начало команды запуска",             // ru_ru
        "Başlatma komutunun başına eklenir",                // tr_tr
        "Dodawane na początku polecenia uruchamiania",      // pl_pl
        "Added at the beginning of the launch command",     // en_us
    ];

    pub fn added_at_the_end_of_the_launch_script() -> &'static str {
        pick(&TABLE_ADDED_AT_THE_END_OF_THE_LAUNCH_SCRIPT, active())
    }

    pub fn added_at_the_end_of_the_launch_script_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADDED_AT_THE_END_OF_THE_LAUNCH_SCRIPT, lang)
    }

    static TABLE_ADDED_AT_THE_END_OF_THE_LAUNCH_SCRIPT: [&str; Lang::COUNT] = [
        "将会添加至启动脚本的最后一行",                   // zh_cn
        "將會新增至啟動腳本的最後一行",                   // zh_tw
        "起動スクリプトの末尾に追加されます",             // ja_jp
        "실행 스크립트 끝에 추가됩니다",                  // ko_kr
        "Wird ans Ende des Startskripts angehängt",       // de_de
        "Ajoutée à la fin du script de lancement",        // fr_fr
        "Se añade al final del script de inicio",         // es_es
        "Adicionado ao final do script de inicialização", // pt_br
        "Добавляется в конец сценария запуска",           // ru_ru
        "Başlatma betiğinin sonuna eklenir",              // tr_tr
        "Dodawane na końcu skryptu uruchamiania",         // pl_pl
        "Added at the end of the launch script",          // en_us
    ];

    pub fn added_before_the_launch_command() -> &'static str {
        pick(&TABLE_ADDED_BEFORE_THE_LAUNCH_COMMAND, active())
    }

    pub fn added_before_the_launch_command_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADDED_BEFORE_THE_LAUNCH_COMMAND, lang)
    }

    static TABLE_ADDED_BEFORE_THE_LAUNCH_COMMAND: [&str; Lang::COUNT] = [
        "将会添加至启动命令的前一行",                   // zh_cn
        "將會新增至啟動命令的前一行",                   // zh_tw
        "起動コマンドの前に追加されます",               // ja_jp
        "실행 명령 앞에 추가됩니다",                    // ko_kr
        "Wird vor dem Startbefehl eingefügt",           // de_de
        "Ajouté avant la commande de lancement",        // fr_fr
        "Se añade antes del comando de inicio",         // es_es
        "Adicionado antes do comando de inicialização", // pt_br
        "Добавляется перед командой запуска",           // ru_ru
        "Başlatma komutundan önce eklenir",             // tr_tr
        "Dodawane przed poleceniem uruchamiania",       // pl_pl
        "Added before the launch command",              // en_us
    ];

    pub fn additional_arguments_for_the_game() -> &'static str {
        pick(&TABLE_ADDITIONAL_ARGUMENTS_FOR_THE_GAME, active())
    }

    pub fn additional_arguments_for_the_game_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADDITIONAL_ARGUMENTS_FOR_THE_GAME, lang)
    }

    static TABLE_ADDITIONAL_ARGUMENTS_FOR_THE_GAME: [&str; Lang::COUNT] = [
        "添加游戏需要的其他参数",               // zh_cn
        "新增遊戲需要的其他參數",               // zh_tw
        "ゲームに渡す追加の引数です",           // ja_jp
        "게임에 전달되는 추가 인수입니다",      // ko_kr
        "Weitere Argumente für das Spiel",      // de_de
        "Arguments additionnels pour le jeu",   // fr_fr
        "Argumentos adicionales para el juego", // es_es
        "Argumentos adicionais para o jogo",    // pt_br
        "Дополнительные аргументы для игры",    // ru_ru
        "Oyun için ek argümanlar",              // tr_tr
        "Dodatkowe argumenty dla gry",          // pl_pl
        "Additional arguments for the game",    // en_us
    ];

    pub fn adds_dfml_ignoreinvalidminecraftcertificates_true_to_jvm_arguments() -> &'static str {
        pick(
            &TABLE_ADDS_DFML_IGNOREINVALIDMINECRAFTCERTIFICATES_TRUE_TO_JVM_ARGUMENTS,
            active(),
        )
    }

    pub fn adds_dfml_ignoreinvalidminecraftcertificates_true_to_jvm_arguments_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_ADDS_DFML_IGNOREINVALIDMINECRAFTCERTIFICATES_TRUE_TO_JVM_ARGUMENTS,
            lang,
        )
    }

    static TABLE_ADDS_DFML_IGNOREINVALIDMINECRAFTCERTIFICATES_TRUE_TO_JVM_ARGUMENTS: [&str;
        Lang::COUNT] = [
        "将 -Dfml.ignoreInvalidMinecraftCertificates=true 添加到 JVM 参数中", // zh_cn
        "將 -Dfml.ignoreInvalidMinecraftCertificates=true 加入 JVM 參數中",   // zh_tw
        "JVM引数に -Dfml.ignoreInvalidMinecraftCertificates=true を追加します", // ja_jp
        "JVM 인수에 -Dfml.ignoreInvalidMinecraftCertificates=true를 추가합니다", // ko_kr
        "Fügt -Dfml.ignoreInvalidMinecraftCertificates=true zu den JVM-Argumenten hinzu", // de_de
        "Ajoute -Dfml.ignoreInvalidMinecraftCertificates=true aux arguments JVM", // fr_fr
        "Añade -Dfml.ignoreInvalidMinecraftCertificates=true a los argumentos JVM", // es_es
        "Adiciona -Dfml.ignoreInvalidMinecraftCertificates=true aos argumentos da JVM", // pt_br
        "Добавляет -Dfml.ignoreInvalidMinecraftCertificates=true в аргументы JVM", // ru_ru
        "JVM argümanlarına -Dfml.ignoreInvalidMinecraftCertificates=true ekler", // tr_tr
        "Dodaje -Dfml.ignoreInvalidMinecraftCertificates=true do argumentów JVM", // pl_pl
        "Adds -Dfml.ignoreInvalidMinecraftCertificates=true to JVM arguments", // en_us
    ];

    pub fn adds_dfml_ignorepatchdiscrepancies_true_to_jvm_arguments() -> &'static str {
        pick(
            &TABLE_ADDS_DFML_IGNOREPATCHDISCREPANCIES_TRUE_TO_JVM_ARGUMENTS,
            active(),
        )
    }

    pub fn adds_dfml_ignorepatchdiscrepancies_true_to_jvm_arguments_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_ADDS_DFML_IGNOREPATCHDISCREPANCIES_TRUE_TO_JVM_ARGUMENTS,
            lang,
        )
    }

    static TABLE_ADDS_DFML_IGNOREPATCHDISCREPANCIES_TRUE_TO_JVM_ARGUMENTS: [&str; Lang::COUNT] = [
        "将 -Dfml.ignorePatchDiscrepancies=true 添加到 JVM 参数中", // zh_cn
        "將 -Dfml.ignorePatchDiscrepancies=true 加入 JVM 參數中",   // zh_tw
        "JVM引数に -Dfml.ignorePatchDiscrepancies=true を追加します", // ja_jp
        "JVM 인수에 -Dfml.ignorePatchDiscrepancies=true를 추가합니다", // ko_kr
        "Fügt -Dfml.ignorePatchDiscrepancies=true zu den JVM-Argumenten hinzu", // de_de
        "Ajoute -Dfml.ignorePatchDiscrepancies=true aux arguments JVM", // fr_fr
        "Añade -Dfml.ignorePatchDiscrepancies=true a los argumentos JVM", // es_es
        "Adiciona -Dfml.ignorePatchDiscrepancies=true aos argumentos da JVM", // pt_br
        "Добавляет -Dfml.ignorePatchDiscrepancies=true в аргументы JVM", // ru_ru
        "JVM argümanlarına -Dfml.ignorePatchDiscrepancies=true ekler", // tr_tr
        "Dodaje -Dfml.ignorePatchDiscrepancies=true do argumentów JVM", // pl_pl
        "Adds -Dfml.ignorePatchDiscrepancies=true to JVM arguments", // en_us
    ];

    pub fn advanced_launch_options() -> &'static str {
        pick(&TABLE_ADVANCED_LAUNCH_OPTIONS, active())
    }

    pub fn advanced_launch_options_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADVANCED_LAUNCH_OPTIONS, lang)
    }

    static TABLE_ADVANCED_LAUNCH_OPTIONS: [&str; Lang::COUNT] = [
        "高级启动选项",                      // zh_cn
        "進階啟動選項",                      // zh_tw
        "高度な起動オプション",              // ja_jp
        "고급 실행 옵션",                    // ko_kr
        "Erweiterte Startoptionen",          // de_de
        "Options de lancement avancées",     // fr_fr
        "Opciones de inicio avanzadas",      // es_es
        "Opções de inicialização avançadas", // pt_br
        "Дополнительные параметры запуска",  // ru_ru
        "Gelişmiş başlatma seçenekleri",     // tr_tr
        "Zaawansowane opcje uruchamiania",   // pl_pl
        "Advanced launch options",           // en_us
    ];

    pub fn appended_after_default_jvm_arguments() -> &'static str {
        pick(&TABLE_APPENDED_AFTER_DEFAULT_JVM_ARGUMENTS, active())
    }

    pub fn appended_after_default_jvm_arguments_in(lang: Lang) -> &'static str {
        pick(&TABLE_APPENDED_AFTER_DEFAULT_JVM_ARGUMENTS, lang)
    }

    static TABLE_APPENDED_AFTER_DEFAULT_JVM_ARGUMENTS: [&str; Lang::COUNT] = [
        "将会放在默认 JVM 参数后面",                               // zh_cn
        "將會附加在預設 JVM 參數之後",                             // zh_tw
        "デフォルトのJVM引数の後に追加されます",                   // ja_jp
        "기본 JVM 인수 뒤에 추가됩니다",                           // ko_kr
        "Wird an die Standard-JVM-Argumente angehängt",            // de_de
        "Ajoutés après les arguments JVM par défaut",              // fr_fr
        "Se añaden después de los argumentos JVM predeterminados", // es_es
        "Adicionados após os argumentos padrão da JVM",            // pt_br
        "Добавляются после стандартных аргументов JVM",            // ru_ru
        "Varsayılan JVM argümanlarının sonuna eklenir",            // tr_tr
        "Dodawane po domyślnych argumentach JVM",                  // pl_pl
        "Appended after default JVM arguments",                    // en_us
    ];

    pub fn auto_allocate_memory() -> &'static str {
        pick(&TABLE_AUTO_ALLOCATE_MEMORY, active())
    }

    pub fn auto_allocate_memory_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUTO_ALLOCATE_MEMORY, lang)
    }

    static TABLE_AUTO_ALLOCATE_MEMORY: [&str; Lang::COUNT] = [
        "自动分配内存",                         // zh_cn
        "自動分配記憶體",                       // zh_tw
        "メモリを自動割り当て",                 // ja_jp
        "메모리 자동 할당",                     // ko_kr
        "Speicher automatisch zuweisen",        // de_de
        "Allocation automatique de la mémoire", // fr_fr
        "Asignar memoria automáticamente",      // es_es
        "Alocar memória automaticamente",       // pt_br
        "Автоматическое выделение памяти",      // ru_ru
        "Belleği otomatik ayır",                // tr_tr
        "Automatyczne przydzielanie pamięci",   // pl_pl
        "Auto-allocate memory",                 // en_us
    ];

    pub fn basic_settings() -> &'static str {
        pick(&TABLE_BASIC_SETTINGS, active())
    }

    pub fn basic_settings_in(lang: Lang) -> &'static str {
        pick(&TABLE_BASIC_SETTINGS, lang)
    }

    static TABLE_BASIC_SETTINGS: [&str; Lang::COUNT] = [
        "基础设置",              // zh_cn
        "基本設定",              // zh_tw
        "基本設定",              // ja_jp
        "기본 설정",             // ko_kr
        "Grundeinstellungen",    // de_de
        "Paramètres de base",    // fr_fr
        "Ajustes básicos",       // es_es
        "Configurações básicas", // pt_br
        "Основные настройки",    // ru_ru
        "Temel ayarlar",         // tr_tr
        "Ustawienia podstawowe", // pl_pl
        "Basic settings",        // en_us
    ];

    pub fn execute_after_launch() -> &'static str {
        pick(&TABLE_EXECUTE_AFTER_LAUNCH, active())
    }

    pub fn execute_after_launch_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXECUTE_AFTER_LAUNCH, lang)
    }

    static TABLE_EXECUTE_AFTER_LAUNCH: [&str; Lang::COUNT] = [
        "启动后执行",                    // zh_cn
        "啟動後執行",                    // zh_tw
        "起動後に実行",                  // ja_jp
        "실행 후 명령",                  // ko_kr
        "Nach dem Start ausführen",      // de_de
        "Exécuter après le lancement",   // fr_fr
        "Ejecutar después del inicio",   // es_es
        "Executar após a inicialização", // pt_br
        "Выполнять после запуска",       // ru_ru
        "Başlattıktan sonra çalıştır",   // tr_tr
        "Wykonaj po uruchomieniu",       // pl_pl
        "Execute after launch",          // en_us
    ];

    pub fn execute_before_launch() -> &'static str {
        pick(&TABLE_EXECUTE_BEFORE_LAUNCH, active())
    }

    pub fn execute_before_launch_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXECUTE_BEFORE_LAUNCH, lang)
    }

    static TABLE_EXECUTE_BEFORE_LAUNCH: [&str; Lang::COUNT] = [
        "启动前执行",                      // zh_cn
        "啟動前執行",                      // zh_tw
        "起動前に実行",                    // ja_jp
        "실행 전 명령",                    // ko_kr
        "Vor dem Start ausführen",         // de_de
        "Exécuter avant le lancement",     // fr_fr
        "Ejecutar antes del inicio",       // es_es
        "Executar antes da inicialização", // pt_br
        "Выполнять перед запуском",        // ru_ru
        "Başlatmadan önce çalıştır",       // tr_tr
        "Wykonaj przed uruchomieniem",     // pl_pl
        "Execute before launch",           // en_us
    ];

    pub fn extra_jvm_arguments() -> &'static str {
        pick(&TABLE_EXTRA_JVM_ARGUMENTS, active())
    }

    pub fn extra_jvm_arguments_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXTRA_JVM_ARGUMENTS, lang)
    }

    static TABLE_EXTRA_JVM_ARGUMENTS: [&str; Lang::COUNT] = [
        "添加 JVM 参数",                 // zh_cn
        "新增 JVM 參數",                 // zh_tw
        "追加のJVM引数",                 // ja_jp
        "추가 JVM 인수",                 // ko_kr
        "Zusätzliche JVM-Argumente",     // de_de
        "Arguments JVM supplémentaires", // fr_fr
        "Argumentos JVM adicionales",    // es_es
        "Argumentos extras da JVM",      // pt_br
        "Дополнительные аргументы JVM",  // ru_ru
        "Ek JVM argümanları",            // tr_tr
        "Dodatkowe argumenty JVM",       // pl_pl
        "Extra JVM arguments",           // en_us
    ];

    pub fn extra_class_paths() -> &'static str {
        pick(&TABLE_EXTRA_CLASS_PATHS, active())
    }

    pub fn extra_class_paths_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXTRA_CLASS_PATHS, lang)
    }

    static TABLE_EXTRA_CLASS_PATHS: [&str; Lang::COUNT] = [
        "添加类路径",                         // zh_cn
        "新增類別路徑",                       // zh_tw
        "追加のクラスパス",                   // ja_jp
        "추가 클래스 경로",                   // ko_kr
        "Zusätzliche Classpaths",             // de_de
        "Chemins de classes supplémentaires", // fr_fr
        "Rutas de clases adicionales",        // es_es
        "Caminhos de classe extras",          // pt_br
        "Дополнительные пути классов",        // ru_ru
        "Ek sınıf yolları",                   // tr_tr
        "Dodatkowe ścieżki klas",             // pl_pl
        "Extra class paths",                  // en_us
    ];

    pub fn extra_game_arguments() -> &'static str {
        pick(&TABLE_EXTRA_GAME_ARGUMENTS, active())
    }

    pub fn extra_game_arguments_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXTRA_GAME_ARGUMENTS, lang)
    }

    static TABLE_EXTRA_GAME_ARGUMENTS: [&str; Lang::COUNT] = [
        "添加游戏参数",                     // zh_cn
        "新增遊戲參數",                     // zh_tw
        "追加のゲーム引数",                 // ja_jp
        "추가 게임 인수",                   // ko_kr
        "Zusätzliche Spielargumente",       // de_de
        "Arguments de jeu supplémentaires", // fr_fr
        "Argumentos adicionales del juego", // es_es
        "Argumentos extras do jogo",        // pt_br
        "Дополнительные аргументы игры",    // ru_ru
        "Ek oyun argümanları",              // tr_tr
        "Dodatkowe argumenty gry",          // pl_pl
        "Extra game arguments",             // en_us
    ];

    pub fn fullscreen() -> &'static str {
        pick(&TABLE_FULLSCREEN, active())
    }

    pub fn fullscreen_in(lang: Lang) -> &'static str {
        pick(&TABLE_FULLSCREEN, lang)
    }

    static TABLE_FULLSCREEN: [&str; Lang::COUNT] = [
        "全屏",                // zh_cn
        "全螢幕",              // zh_tw
        "フルスクリーン",      // ja_jp
        "전체 화면",           // ko_kr
        "Vollbild",            // de_de
        "Plein écran",         // fr_fr
        "Pantalla completa",   // es_es
        "Tela cheia",          // pt_br
        "Полноэкранный режим", // ru_ru
        "Tam ekran",           // tr_tr
        "Pełny ekran",         // pl_pl
        "Fullscreen",          // en_us
    ];

    pub fn game() -> &'static str {
        pick(&TABLE_GAME, active())
    }

    pub fn game_in(lang: Lang) -> &'static str {
        pick(&TABLE_GAME, lang)
    }

    static TABLE_GAME: [&str; Lang::COUNT] = [
        "Game", // zh_cn
        "Game", // zh_tw
        "Game", // ja_jp
        "Game", // ko_kr
        "Game", // de_de
        "Game", // fr_fr
        "Game", // es_es
        "Game", // pt_br
        "Game", // ru_ru
        "Game", // tr_tr
        "Game", // pl_pl
        "Game", // en_us
    ];

    pub fn game_window_size() -> &'static str {
        pick(&TABLE_GAME_WINDOW_SIZE, active())
    }

    pub fn game_window_size_in(lang: Lang) -> &'static str {
        pick(&TABLE_GAME_WINDOW_SIZE, lang)
    }

    static TABLE_GAME_WINDOW_SIZE: [&str; Lang::COUNT] = [
        "游戏窗口大小",                   // zh_cn
        "遊戲視窗大小",                   // zh_tw
        "ゲームウィンドウサイズ",         // ja_jp
        "게임 창 크기",                   // ko_kr
        "Fenstergröße im Spiel",          // de_de
        "Taille de la fenêtre de jeu",    // fr_fr
        "Tamaño de la ventana del juego", // es_es
        "Tamanho da janela do jogo",      // pt_br
        "Размер окна игры",               // ru_ru
        "Oyun penceresi boyutu",          // tr_tr
        "Rozmiar okna gry",               // pl_pl
        "Game window size",               // en_us
    ];

    pub fn h() -> &'static str {
        pick(&TABLE_H, active())
    }

    pub fn h_in(lang: Lang) -> &'static str {
        pick(&TABLE_H, lang)
    }

    static TABLE_H: [&str; Lang::COUNT] = [
        "高",   // zh_cn
        "高",   // zh_tw
        "高さ", // ja_jp
        "높이", // ko_kr
        "H",    // de_de
        "H",    // fr_fr
        "Alto", // es_es
        "A",    // pt_br
        "В",    // ru_ru
        "Y",    // tr_tr
        "W",    // pl_pl
        "H",    // en_us
    ];

    pub fn ignore_invalid_minecraft_certificates() -> &'static str {
        pick(&TABLE_IGNORE_INVALID_MINECRAFT_CERTIFICATES, active())
    }

    pub fn ignore_invalid_minecraft_certificates_in(lang: Lang) -> &'static str {
        pick(&TABLE_IGNORE_INVALID_MINECRAFT_CERTIFICATES, lang)
    }

    static TABLE_IGNORE_INVALID_MINECRAFT_CERTIFICATES: [&str; Lang::COUNT] = [
        "忽略无效的 Minecraft 凭证",                           // zh_cn
        "忽略無效的 Minecraft 憑證",                           // zh_tw
        "無効なMinecraft証明書を無視",                         // ja_jp
        "잘못된 Minecraft 인증서 무시",                        // ko_kr
        "Ungültige Minecraft-Zertifikate ignorieren",          // de_de
        "Ignorer les certificats Minecraft invalides",         // fr_fr
        "Ignorar certificados no válidos de Minecraft",        // es_es
        "Ignorar certificados inválidos do Minecraft",         // pt_br
        "Игнорировать недействительные сертификаты Minecraft", // ru_ru
        "Geçersiz Minecraft sertifikalarını yoksay",           // tr_tr
        "Ignoruj nieprawidłowe certyfikaty Minecraft",         // pl_pl
        "Ignore invalid Minecraft certificates",               // en_us
    ];

    pub fn ignore_patch_discrepancies() -> &'static str {
        pick(&TABLE_IGNORE_PATCH_DISCREPANCIES, active())
    }

    pub fn ignore_patch_discrepancies_in(lang: Lang) -> &'static str {
        pick(&TABLE_IGNORE_PATCH_DISCREPANCIES, lang)
    }

    static TABLE_IGNORE_PATCH_DISCREPANCIES: [&str; Lang::COUNT] = [
        "忽略补丁差异",                      // zh_cn
        "忽略補丁差異",                      // zh_tw
        "パッチの不整合を無視",              // ja_jp
        "패치 불일치 무시",                  // ko_kr
        "Patch-Diskrepanzen ignorieren",     // de_de
        "Ignorer les divergences de patchs", // fr_fr
        "Ignorar discrepancias de parches",  // es_es
        "Ignorar divergências de patches",   // pt_br
        "Игнорировать расхождения патчей",   // ru_ru
        "Yama tutarsızlıklarını yoksay",     // tr_tr
        "Ignoruj rozbieżności łatek",        // pl_pl
        "Ignore patch discrepancies",        // en_us
    ];

    pub fn java_garbage_collector() -> &'static str {
        pick(&TABLE_JAVA_GARBAGE_COLLECTOR, active())
    }

    pub fn java_garbage_collector_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAVA_GARBAGE_COLLECTOR, lang)
    }

    static TABLE_JAVA_GARBAGE_COLLECTOR: [&str; Lang::COUNT] = [
        "Java 垃圾回收器",              // zh_cn
        "Java 垃圾回收器",              // zh_tw
        "Javaガベージコレクター",       // ja_jp
        "Java 가비지 컬렉터",           // ko_kr
        "Java-Garbage-Collector",       // de_de
        "Ramasse-miettes Java",         // fr_fr
        "Recolector de basura de Java", // es_es
        "Garbage collector do Java",    // pt_br
        "Сборщик мусора Java",          // ru_ru
        "Java çöp toplayıcı",           // tr_tr
        "Garbage collector Javy",       // pl_pl
        "Java garbage collector",       // en_us
    ];

    pub fn manual_memory_allocation() -> &'static str {
        pick(&TABLE_MANUAL_MEMORY_ALLOCATION, active())
    }

    pub fn manual_memory_allocation_in(lang: Lang) -> &'static str {
        pick(&TABLE_MANUAL_MEMORY_ALLOCATION, lang)
    }

    static TABLE_MANUAL_MEMORY_ALLOCATION: [&str; Lang::COUNT] = [
        "手动分配内存",                      // zh_cn
        "手動分配記憶體",                    // zh_tw
        "メモリを手動割り当て",              // ja_jp
        "메모리 수동 할당",                  // ko_kr
        "Manuelle Speicherzuweisung",        // de_de
        "Allocation manuelle de la mémoire", // fr_fr
        "Asignación manual de memoria",      // es_es
        "Alocação manual de memória",        // pt_br
        "Выделение памяти вручную",          // ru_ru
        "Elle bellek ayırma",                // tr_tr
        "Ręczne przydzielanie pamięci",      // pl_pl
        "Manual memory allocation",          // en_us
    ];

    pub fn manually_set_the_maximum_java_heap_size() -> &'static str {
        pick(&TABLE_MANUALLY_SET_THE_MAXIMUM_JAVA_HEAP_SIZE, active())
    }

    pub fn manually_set_the_maximum_java_heap_size_in(lang: Lang) -> &'static str {
        pick(&TABLE_MANUALLY_SET_THE_MAXIMUM_JAVA_HEAP_SIZE, lang)
    }

    static TABLE_MANUALLY_SET_THE_MAXIMUM_JAVA_HEAP_SIZE: [&str; Lang::COUNT] = [
        "手动指定 Java 堆的最大大小",                           // zh_cn
        "手動指定 Java 堆積的最大大小",                         // zh_tw
        "Javaヒープの最大サイズを手動で設定します",             // ja_jp
        "Java 최대 힙 크기를 직접 설정합니다",                  // ko_kr
        "Legt die maximale Java-Heap-Größe manuell fest",       // de_de
        "Définit manuellement la taille maximale du tas Java",  // fr_fr
        "Define manualmente el tamaño máximo del heap de Java", // es_es
        "Define manualmente o tamanho máximo do heap do Java",  // pt_br
        "Задайте максимальный размер кучи Java вручную",        // ru_ru
        "Maksimum Java heap boyutunu elle ayarlayın",           // tr_tr
        "Ręcznie ustawia maksymalny rozmiar sterty Javy",       // pl_pl
        "Manually set the maximum Java heap size",              // en_us
    ];

    pub fn memory() -> &'static str {
        pick(&TABLE_MEMORY, active())
    }

    pub fn memory_in(lang: Lang) -> &'static str {
        pick(&TABLE_MEMORY, lang)
    }

    static TABLE_MEMORY: [&str; Lang::COUNT] = [
        "内存",     // zh_cn
        "記憶體",   // zh_tw
        "メモリ",   // ja_jp
        "메모리",   // ko_kr
        "Speicher", // de_de
        "Mémoire",  // fr_fr
        "Memoria",  // es_es
        "Memória",  // pt_br
        "Память",   // ru_ru
        "Bellek",   // tr_tr
        "Pamięć",   // pl_pl
        "Memory",   // en_us
    ];

    pub fn quit_launcher_after_launching_game() -> &'static str {
        pick(&TABLE_QUIT_LAUNCHER_AFTER_LAUNCHING_GAME, active())
    }

    pub fn quit_launcher_after_launching_game_in(lang: Lang) -> &'static str {
        pick(&TABLE_QUIT_LAUNCHER_AFTER_LAUNCHING_GAME, lang)
    }

    static TABLE_QUIT_LAUNCHER_AFTER_LAUNCHING_GAME: [&str; Lang::COUNT] = [
        "启动游戏后退出启动器",                         // zh_cn
        "啟動遊戲後離開啟動器",                         // zh_tw
        "ゲーム起動後にランチャーを終了",               // ja_jp
        "게임 실행 후 런처 종료",                       // ko_kr
        "Launcher nach Spielstart beenden",             // de_de
        "Quitter le lanceur après le lancement du jeu", // fr_fr
        "Cerrar el launcher tras iniciar el juego",     // es_es
        "Fechar o launcher após iniciar o jogo",        // pt_br
        "Закрывать лаунчер после запуска игры",         // ru_ru
        "Oyun başlatıldıktan sonra başlatıcıdan çık",   // tr_tr
        "Zamykaj launcher po uruchomieniu gry",         // pl_pl
        "Quit launcher after launching game",           // en_us
    ];

    pub fn separated_by_semicolons_on_windows_colons_on_other_systems() -> &'static str {
        pick(
            &TABLE_SEPARATED_BY_SEMICOLONS_ON_WINDOWS_COLONS_ON_OTHER_SYSTEMS,
            active(),
        )
    }

    pub fn separated_by_semicolons_on_windows_colons_on_other_systems_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_SEPARATED_BY_SEMICOLONS_ON_WINDOWS_COLONS_ON_OTHER_SYSTEMS,
            lang,
        )
    }

    static TABLE_SEPARATED_BY_SEMICOLONS_ON_WINDOWS_COLONS_ON_OTHER_SYSTEMS: [&str; Lang::COUNT] = [
        "Windows 下用分号隔开，其他系统用冒号",     // zh_cn
        "Windows 下以分號分隔，其他系統以冒號分隔", // zh_tw
        "Windowsではセミコロン、その他のOSではコロンで区切ります", // ja_jp
        "Windows에서는 세미콜론(;), 그 외 운영체제에서는 콜론(:)으로 구분합니다", // ko_kr
        "Unter Windows durch Semikolons getrennt, auf anderen Systemen durch Doppelpunkte", // de_de
        "Séparés par des points-virgules sous Windows, des deux-points sur les autres systèmes", // fr_fr
        "Separadas por punto y coma en Windows y por dos puntos en otros sistemas", // es_es
        "Separados por ponto e vírgula no Windows e por dois-pontos nos demais sistemas", // pt_br
        "Разделяются точкой с запятой в Windows и двоеточием в других системах",    // ru_ru
        "Windows'ta noktalı virgül, diğer sistemlerde iki nokta ile ayrılır",       // tr_tr
        "W Windows oddzielane średnikami, w innych systemach dwukropkami",          // pl_pl
        "Separated by semicolons on Windows, colons on other systems",              // en_us
    ];

    pub fn skip_game_file_check() -> &'static str {
        pick(&TABLE_SKIP_GAME_FILE_CHECK, active())
    }

    pub fn skip_game_file_check_in(lang: Lang) -> &'static str {
        pick(&TABLE_SKIP_GAME_FILE_CHECK, lang)
    }

    static TABLE_SKIP_GAME_FILE_CHECK: [&str; Lang::COUNT] = [
        "跳过游戏文件检查",                            // zh_cn
        "略過遊戲檔案檢查",                            // zh_tw
        "ゲームファイルの検証をスキップ",              // ja_jp
        "게임 파일 검사 건너뛰기",                     // ko_kr
        "Prüfung der Spieldateien überspringen",       // de_de
        "Ignorer la vérification des fichiers du jeu", // fr_fr
        "Omitir verificación de archivos del juego",   // es_es
        "Ignorar verificação dos arquivos do jogo",    // pt_br
        "Пропускать проверку файлов игры",             // ru_ru
        "Oyun dosyası kontrolünü atla",                // tr_tr
        "Pomiń sprawdzanie plików gry",                // pl_pl
        "Skip game file check",                        // en_us
    ];

    pub fn w() -> &'static str {
        pick(&TABLE_W, active())
    }

    pub fn w_in(lang: Lang) -> &'static str {
        pick(&TABLE_W, lang)
    }

    static TABLE_W: [&str; Lang::COUNT] = [
        "宽",    // zh_cn
        "寬",    // zh_tw
        "幅",    // ja_jp
        "너비",  // ko_kr
        "B",     // de_de
        "L",     // fr_fr
        "Ancho", // es_es
        "L",     // pt_br
        "Ш",     // ru_ru
        "G",     // tr_tr
        "S",     // pl_pl
        "W",     // en_us
    ];

    pub fn wrap_command() -> &'static str {
        pick(&TABLE_WRAP_COMMAND, active())
    }

    pub fn wrap_command_in(lang: Lang) -> &'static str {
        pick(&TABLE_WRAP_COMMAND, lang)
    }

    static TABLE_WRAP_COMMAND: [&str; Lang::COUNT] = [
        "包装命令",                 // zh_cn
        "包裝命令",                 // zh_tw
        "ラップコマンド",           // ja_jp
        "명령 감싸기",              // ko_kr
        "Wrapper-Befehl",           // de_de
        "Commande d'encapsulation", // fr_fr
        "Envolver comando",         // es_es
        "Comando wrapper",          // pt_br
        "Команда-обертка",          // ru_ru
        "Komutu sarmala",           // tr_tr
        "Opakuj polecenie",         // pl_pl
        "Wrap command",             // en_us
    ];
}

/// SettingsGeneral strings.
pub mod general {
    use super::super::{Lang, active, pick};

    pub fn auto_update() -> &'static str {
        pick(&TABLE_AUTO_UPDATE, active())
    }

    pub fn auto_update_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUTO_UPDATE, lang)
    }

    static TABLE_AUTO_UPDATE: [&str; Lang::COUNT] = [
        "自动更新",                  // zh_cn
        "自動更新",                  // zh_tw
        "自動アップデート",          // ja_jp
        "자동 업데이트",             // ko_kr
        "Automatische Updates",      // de_de
        "Mise à jour automatique",   // fr_fr
        "Actualización automática",  // es_es
        "Atualização automática",    // pt_br
        "Автообновление",            // ru_ru
        "Otomatik güncelleme",       // tr_tr
        "Automatyczne aktualizacje", // pl_pl
        "Auto update",               // en_us
    ];

    pub fn beta() -> &'static str {
        pick(&TABLE_BETA, active())
    }

    pub fn beta_in(lang: Lang) -> &'static str {
        pick(&TABLE_BETA, lang)
    }

    static TABLE_BETA: [&str; Lang::COUNT] = [
        "测试版",   // zh_cn
        "測試版",   // zh_tw
        "ベータ版", // ja_jp
        "베타",     // ko_kr
        "Beta",     // de_de
        "Bêta",     // fr_fr
        "Beta",     // es_es
        "Beta",     // pt_br
        "Бета",     // ru_ru
        "Beta",     // tr_tr
        "Beta",     // pl_pl
        "Beta",     // en_us
    ];

    pub fn controls_how_frequently_the_launcher_receives_updates() -> &'static str {
        pick(
            &TABLE_CONTROLS_HOW_FREQUENTLY_THE_LAUNCHER_RECEIVES_UPDATES,
            active(),
        )
    }

    pub fn controls_how_frequently_the_launcher_receives_updates_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_CONTROLS_HOW_FREQUENTLY_THE_LAUNCHER_RECEIVES_UPDATES,
            lang,
        )
    }

    static TABLE_CONTROLS_HOW_FREQUENTLY_THE_LAUNCHER_RECEIVES_UPDATES: [&str; Lang::COUNT] = [
        "控制启动器获取更新的频率",                           // zh_cn
        "控制啟動器取得更新的頻率",                           // zh_tw
        "ランチャーがアップデートを受け取る頻度を制御します", // ja_jp
        "런처가 업데이트를 받는 빈도를 설정합니다",           // ko_kr
        "Steuert, wie häufig der Launcher Updates erhält",    // de_de
        "Contrôle la fréquence à laquelle le lanceur reçoit les mises à jour", // fr_fr
        "Controla la frecuencia con la que el launcher recibe actualizaciones", // es_es
        "Controla com que frequência o launcher recebe atualizações", // pt_br
        "Определяет частоту получения обновлений лаунчером",  // ru_ru
        "Başlatıcının güncellemeleri ne sıklıkla alacağını belirler", // tr_tr
        "Steruje częstotliwością otrzymywania aktualizacji przez launcher", // pl_pl
        "Controls how frequently the launcher receives updates", // en_us
    ];

    pub fn data_storage() -> &'static str {
        pick(&TABLE_DATA_STORAGE, active())
    }

    pub fn data_storage_in(lang: Lang) -> &'static str {
        pick(&TABLE_DATA_STORAGE, lang)
    }

    static TABLE_DATA_STORAGE: [&str; Lang::COUNT] = [
        "数据存储",                // zh_cn
        "資料儲存",                // zh_tw
        "データの保存先",          // ja_jp
        "데이터 저장소",           // ko_kr
        "Datenspeicher",           // de_de
        "Stockage des données",    // fr_fr
        "Almacenamiento de datos", // es_es
        "Armazenamento de dados",  // pt_br
        "Хранилище данных",        // ru_ru
        "Veri depolama",           // tr_tr
        "Przechowywanie danych",   // pl_pl
        "Data storage",            // en_us
    ];

    pub fn follow_system() -> &'static str {
        pick(&TABLE_FOLLOW_SYSTEM, active())
    }

    pub fn follow_system_in(lang: Lang) -> &'static str {
        pick(&TABLE_FOLLOW_SYSTEM, lang)
    }

    static TABLE_FOLLOW_SYSTEM: [&str; Lang::COUNT] = [
        "跟随系统设置",             // zh_cn
        "跟隨系統設定",             // zh_tw
        "システムに従う",           // ja_jp
        "시스템 설정 따르기",       // ko_kr
        "Systemstandard verwenden", // de_de
        "Suivre le système",        // fr_fr
        "Seguir el sistema",        // es_es
        "Seguir o sistema",         // pt_br
        "Как в системе",            // ru_ru
        "Sistemi takip et",         // tr_tr
        "Zgodnie z systemem",       // pl_pl
        "Follow system",            // en_us
    ];

    pub fn instances_and_game_data() -> &'static str {
        pick(&TABLE_INSTANCES_AND_GAME_DATA, active())
    }

    pub fn instances_and_game_data_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTANCES_AND_GAME_DATA, lang)
    }

    static TABLE_INSTANCES_AND_GAME_DATA: [&str; Lang::COUNT] = [
        "实例与游戏数据",               // zh_cn
        "實例與遊戲資料",               // zh_tw
        "インスタンスとゲームデータ",   // ja_jp
        "인스턴스 및 게임 데이터",      // ko_kr
        "Instanzen und Spieldaten",     // de_de
        "Instances et données de jeu",  // fr_fr
        "Instancias y datos del juego", // es_es
        "Instâncias e dados do jogo",   // pt_br
        "Сборки и игровые данные",      // ru_ru
        "Örnekler ve oyun verileri",    // tr_tr
        "Instancje i dane gry",         // pl_pl
        "Instances and game data",      // en_us
    ];

    pub fn language() -> &'static str {
        pick(&TABLE_LANGUAGE, active())
    }

    pub fn language_in(lang: Lang) -> &'static str {
        pick(&TABLE_LANGUAGE, lang)
    }

    static TABLE_LANGUAGE: [&str; Lang::COUNT] = [
        "语言",     // zh_cn
        "語言",     // zh_tw
        "言語",     // ja_jp
        "언어",     // ko_kr
        "Sprache",  // de_de
        "Langue",   // fr_fr
        "Idioma",   // es_es
        "Idioma",   // pt_br
        "Язык",     // ru_ru
        "Dil",      // tr_tr
        "Język",    // pl_pl
        "Language", // en_us
    ];

    pub fn launcher_data() -> &'static str {
        pick(&TABLE_LAUNCHER_DATA, active())
    }

    pub fn launcher_data_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAUNCHER_DATA, lang)
    }

    static TABLE_LAUNCHER_DATA: [&str; Lang::COUNT] = [
        "启动器数据",          // zh_cn
        "啟動器資料",          // zh_tw
        "ランチャーのデータ",  // ja_jp
        "런처 데이터",         // ko_kr
        "Launcher-Daten",      // de_de
        "Données du launcher", // fr_fr
        "Datos del launcher",  // es_es
        "Dados do launcher",   // pt_br
        "Данные лаунчера",     // ru_ru
        "Başlatıcı verileri",  // tr_tr
        "Dane launchera",      // pl_pl
        "Launcher data",       // en_us
    ];

    pub fn minecraft_install() -> &'static str {
        pick(&TABLE_MINECRAFT_INSTALL, active())
    }

    pub fn minecraft_install_in(lang: Lang) -> &'static str {
        pick(&TABLE_MINECRAFT_INSTALL, lang)
    }

    static TABLE_MINECRAFT_INSTALL: [&str; Lang::COUNT] = [
        "Minecraft 安装",            // zh_cn
        "Minecraft 安裝",            // zh_tw
        "Minecraft インストール",    // ja_jp
        "Minecraft 설치",            // ko_kr
        "Minecraft-Installation",    // de_de
        "Installation de Minecraft", // fr_fr
        "Instalación de Minecraft",  // es_es
        "Instalação do Minecraft",   // pt_br
        "Установка Minecraft",       // ru_ru
        "Minecraft kurulumu",        // tr_tr
        "Instalacja Minecraft",      // pl_pl
        "Minecraft install",         // en_us
    ];

    pub fn open_setup_wizard() -> &'static str {
        pick(&TABLE_OPEN_SETUP_WIZARD, active())
    }

    pub fn open_setup_wizard_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_SETUP_WIZARD, lang)
    }

    static TABLE_OPEN_SETUP_WIZARD: [&str; Lang::COUNT] = [
        "打开设置向导",                        // zh_cn
        "開啟設定精靈",                        // zh_tw
        "セットアップウィザードを開く",        // ja_jp
        "설정 마법사 열기",                    // ko_kr
        "Ersteinrichtungs-Assistent öffnen",   // de_de
        "Ouvrir l'assistant de configuration", // fr_fr
        "Abrir el asistente de configuración", // es_es
        "Abrir assistente de configuração",    // pt_br
        "Открыть мастер настройки",            // ru_ru
        "Kurulum sihirbazını aç",              // tr_tr
        "Otwórz kreatora konfiguracji",        // pl_pl
        "Open setup wizard",                   // en_us
    ];

    pub fn stable() -> &'static str {
        pick(&TABLE_STABLE, active())
    }

    pub fn stable_in(lang: Lang) -> &'static str {
        pick(&TABLE_STABLE, lang)
    }

    static TABLE_STABLE: [&str; Lang::COUNT] = [
        "正式版",     // zh_cn
        "穩定版",     // zh_tw
        "安定版",     // ja_jp
        "안정",       // ko_kr
        "Stabil",     // de_de
        "Stable",     // fr_fr
        "Estable",    // es_es
        "Estável",    // pt_br
        "Стабильный", // ru_ru
        "Kararlı",    // tr_tr
        "Stabilny",   // pl_pl
        "Stable",     // en_us
    ];

    pub fn update_channel() -> &'static str {
        pick(&TABLE_UPDATE_CHANNEL, active())
    }

    pub fn update_channel_in(lang: Lang) -> &'static str {
        pick(&TABLE_UPDATE_CHANNEL, lang)
    }

    static TABLE_UPDATE_CHANNEL: [&str; Lang::COUNT] = [
        "更新通道",                 // zh_cn
        "更新頻道",                 // zh_tw
        "アップデートチャンネル",   // ja_jp
        "업데이트 채널",            // ko_kr
        "Update-Kanal",             // de_de
        "Canal de mise à jour",     // fr_fr
        "Canal de actualizaciones", // es_es
        "Canal de atualização",     // pt_br
        "Канал обновлений",         // ru_ru
        "Güncelleme kanalı",        // tr_tr
        "Kanał aktualizacji",       // pl_pl
        "Update channel",           // en_us
    ];

    pub fn updates_are_provided_by_your_package_manager() -> &'static str {
        pick(
            &TABLE_UPDATES_ARE_PROVIDED_BY_YOUR_PACKAGE_MANAGER,
            active(),
        )
    }

    pub fn updates_are_provided_by_your_package_manager_in(lang: Lang) -> &'static str {
        pick(&TABLE_UPDATES_ARE_PROVIDED_BY_YOUR_PACKAGE_MANAGER, lang)
    }

    static TABLE_UPDATES_ARE_PROVIDED_BY_YOUR_PACKAGE_MANAGER: [&str; Lang::COUNT] = [
        "更新由包管理器提供",                                               // zh_cn
        "更新由套件管理員提供",                                             // zh_tw
        "アップデートはパッケージマネージャーから提供されます",             // ja_jp
        "업데이트는 패키지 관리자가 제공합니다",                            // ko_kr
        "Updates werden von deinem Paketmanager bereitgestellt",            // de_de
        "Les mises à jour sont fournies par votre gestionnaire de paquets", // fr_fr
        "Las actualizaciones las proporciona tu gestor de paquetes",        // es_es
        "As atualizações são fornecidas pelo seu gerenciador de pacotes",   // pt_br
        "Обновления предоставляются вашим менеджером пакетов",              // ru_ru
        "Güncellemeler paket yöneticiniz tarafından sağlanır",              // tr_tr
        "Aktualizacje są dostarczane przez menedżer pakietów",              // pl_pl
        "Updates are provided by your package manager",                     // en_us
    ];
}

/// SettingsJvm strings.
pub mod jvm {
    use super::super::{Lang, active, pick};

    pub fn allow_system_java_runtimes() -> &'static str {
        pick(&TABLE_ALLOW_SYSTEM_JAVA_RUNTIMES, active())
    }

    pub fn allow_system_java_runtimes_in(lang: Lang) -> &'static str {
        pick(&TABLE_ALLOW_SYSTEM_JAVA_RUNTIMES, lang)
    }

    static TABLE_ALLOW_SYSTEM_JAVA_RUNTIMES: [&str; Lang::COUNT] = [
        "允许使用系统中的这些 Java 环境启动游戏", // zh_cn
        "允許使用系統中的這些 Java 環境啟動遊戲", // zh_tw
        "システム上のこれらの Java ランタイムでのゲーム起動を許可する", // ja_jp
        "시스템의 이 Java 환경으로 게임을 실행하도록 허용", // ko_kr
        "Spielstart mit diesen Java-Umgebungen des Systems erlauben", // de_de
        "Autoriser le lancement du jeu avec ces environnements Java du système", // fr_fr
        "Permitir lanzar el juego con estos entornos Java del sistema", // es_es
        "Permitir iniciar o jogo com estes ambientes Java do sistema", // pt_br
        "Разрешить запуск игры с этими средами Java из системы", // ru_ru
        "Oyunu sistemdeki bu Java ortamlarıyla başlatmaya izin ver", // tr_tr
        "Zezwól na uruchamianie gry z tymi środowiskami Java w systemie", // pl_pl
        "Allow launching the game with these system Java runtimes", // en_us
    ];

    pub fn auto_install() -> &'static str {
        pick(&TABLE_AUTO_INSTALL, active())
    }

    pub fn auto_install_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUTO_INSTALL, lang)
    }

    static TABLE_AUTO_INSTALL: [&str; Lang::COUNT] = [
        "自动安装 Java 运行环境",                         // zh_cn
        "自動安裝 Java 執行環境",                         // zh_tw
        "Javaランタイムを自動インストール",               // ja_jp
        "Java 런타임 자동 설치",                          // ko_kr
        "Java-Laufzeitumgebung automatisch installieren", // de_de
        "Installation automatique du runtime Java",       // fr_fr
        "Instalar automáticamente el runtime de Java",    // es_es
        "Instalar runtime do Java automaticamente",       // pt_br
        "Автоустановка среды Java",                       // ru_ru
        "Java çalışma ortamını otomatik kur",             // tr_tr
        "Automatyczna instalacja środowiska Java",        // pl_pl
        "Auto-install Java runtime",                      // en_us
    ];

    pub fn scanning() -> &'static str {
        pick(&TABLE_SCANNING, active())
    }

    pub fn scanning_in(lang: Lang) -> &'static str {
        pick(&TABLE_SCANNING, lang)
    }

    static TABLE_SCANNING: [&str; Lang::COUNT] = [
        "正在扫描已安装的 Java 运行环境",                           // zh_cn
        "正在掃描已安裝的 Java 執行環境",                           // zh_tw
        "インストール済みのJavaランタイムをスキャン中",             // ja_jp
        "설치된 Java 런타임 확인 중",                               // ko_kr
        "Installierte Java-Laufzeitumgebungen werden gesucht",      // de_de
        "Recherche des runtimes Java installés",                    // fr_fr
        "Buscando runtimes de Java instalados",                     // es_es
        "Procurando runtimes do Java instalados",                   // pt_br
        "Поиск установленных сред Java",                            // ru_ru
        "Kurulu Java çalışma ortamları taranıyor",                  // tr_tr
        "Skanowanie w poszukiwaniu zainstalowanych środowisk Java", // pl_pl
        "Scanning for installed Java runtimes",                     // en_us
    ];

    pub fn auto_install_description() -> &'static str {
        pick(&TABLE_AUTO_INSTALL_DESCRIPTION, active())
    }

    pub fn auto_install_description_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUTO_INSTALL_DESCRIPTION, lang)
    }

    static TABLE_AUTO_INSTALL_DESCRIPTION: [&str; Lang::COUNT] = [
        "开启后，启动器将在启动前会根据版本信息自动下载合适的 Java 运行环境。关闭后将仅尝试使用系统中已安装的 Java 启动游戏", // zh_cn
        "開啟後，啟動器會在啟動前根據版本資訊自動下載合適的 Java 執行環境。關閉後僅會使用系統中已安裝的 Java 啟動遊戲", // zh_tw
        "有効にすると、起動前に適切なJavaランタイムを自動的にダウンロードします。無効にした場合は、システムにインストールされたJavaのみを使用します", // ja_jp
        "활성화하면 실행 전에 런처가 적절한 Java 런타임을 자동으로 다운로드합니다. 비활성화하면 시스템에 설치된 Java만 사용합니다", // ko_kr
        "Wenn aktiviert, lädt der Launcher vor dem Start automatisch die passende Java-Laufzeitumgebung herunter. Wenn deaktiviert, wird nur systeminstalliertes Java verwendet", // de_de
        "Lorsqu'elle est activée, cette option télécharge automatiquement le runtime Java approprié avant le lancement. Sinon, seuls les Java installés sur le système seront utilisés", // fr_fr
        "Si está activado, el launcher descargará automáticamente el runtime de Java adecuado antes de iniciar el juego. Si está desactivado, solo se usará el Java instalado en el sistema", // es_es
        "Quando ativado, o launcher baixará automaticamente o runtime adequado do Java antes de iniciar o jogo. Quando desativado, apenas o Java instalado no sistema será usado", // pt_br
        "Если включено, лаунчер автоматически загрузит подходящую среду Java перед запуском. Если отключено, используется только Java, установленная в системе", // ru_ru
        "Etkinleştirildiğinde, başlatıcı oyundan önce uygun Java çalışma ortamını otomatik olarak indirir. Devre dışı bırakıldığında yalnızca sisteme kurulmuş Java kullanılır", // tr_tr
        "Po włączeniu launcher automatycznie pobierze odpowiednie środowisko Java przed uruchomieniem. Po wyłączeniu używane będzie wyłącznie Java zainstalowana w systemie", // pl_pl
        "When enabled, the launcher will automatically download the appropriate Java runtime before launching. When disabled, only system-installed Java will be used", // en_us
    ];

    pub fn no_runtimes_description() -> &'static str {
        pick(&TABLE_NO_RUNTIMES_DESCRIPTION, active())
    }

    pub fn no_runtimes_description_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_RUNTIMES_DESCRIPTION, lang)
    }

    static TABLE_NO_RUNTIMES_DESCRIPTION: [&str; Lang::COUNT] = [
        "开启「优先使用 Mojang 提供的 Java 运行环境」后，Conic Launcher 会自动从 Mojang 服务器下载所需的 Java 运行环境", // zh_cn
        "開啟「優先使用 Mojang 提供的 Java 執行環境」後，Conic Launcher 會自動從 Mojang 伺服器下載所需的 Java 執行環境", // zh_tw
        "「Mojang提供のJavaランタイムを優先」を有効にすると、Conic Launcher が必要なJavaをMojangのサーバーから自動的にダウンロードします", // ja_jp
        "\"Mojang 제공 Java 런타임 우선 사용\"을 활성화하면 Conic Launcher가 Mojang 서버에서 필요한 Java를 자동으로 다운로드합니다", // ko_kr
        "Nach dem Aktivieren von „Bevorzugt von Mojang bereitgestellte Java-Laufzeitumgebung“ lädt Conic Launcher das benötigte Java automatisch von den Mojang-Servern herunter", // de_de
        "Après avoir activé « Préférer le runtime Java fourni par Mojang », Conic Launcher téléchargera automatiquement le Java requis depuis les serveurs de Mojang", // fr_fr
        "Tras activar «Instalar automáticamente el runtime de Java», Conic Launcher descargará automáticamente el Java necesario de los servidores de Mojang", // es_es
        "Após ativar \"Runtime do Java fornecido pela Mojang\", o Conic Launcher baixará automaticamente o Java necessário dos servidores da Mojang", // pt_br
        "После включения «Предпочитать среду Java от Mojang» Conic Launcher автоматически загрузит необходимую Java с серверов Mojang", // ru_ru
        "\"Mojang tarafından sağlanan Java çalışma ortamını tercih et\" seçeneği etkinleştirildikten sonra Conic Launcher, gerekli Java'yı Mojang sunucularından otomatik olarak indirecektir", // tr_tr
        "Po włączeniu opcji „Automatyczna instalacja środowiska Java” Conic Launcher automatycznie pobierze wymaganą wersję Java z serwerów Mojang", // pl_pl
        "After enabling \"Prefer Mojang-provided Java runtime\", Conic Launcher will automatically download the required Java from Mojang servers", // en_us
    ];

    pub fn no_runtimes() -> &'static str {
        pick(&TABLE_NO_RUNTIMES, active())
    }

    pub fn no_runtimes_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_RUNTIMES, lang)
    }

    static TABLE_NO_RUNTIMES: [&str; Lang::COUNT] = [
        "未检测到已安装的 Java 运行环境",                         // zh_cn
        "未偵測到已安裝的 Java 執行環境",                         // zh_tw
        "インストール済みのJavaランタイムが検出されませんでした", // ja_jp
        "설치된 Java 런타임을 감지하지 못했습니다",               // ko_kr
        "Keine installierten Java-Laufzeitumgebungen gefunden",   // de_de
        "Aucun runtime Java installé détecté",                    // fr_fr
        "No se han detectado runtimes de Java instalados",        // es_es
        "Nenhum runtime do Java instalado detectado",             // pt_br
        "Установленные среды Java не обнаружены",                 // ru_ru
        "Kurulu Java çalışma ortamı bulunamadı",                  // tr_tr
        "Nie wykryto zainstalowanych środowisk Java",             // pl_pl
        "No installed Java runtimes detected",                    // en_us
    ];

    pub fn scan_failed() -> &'static str {
        pick(&TABLE_SCAN_FAILED, active())
    }

    pub fn scan_failed_in(lang: Lang) -> &'static str {
        pick(&TABLE_SCAN_FAILED, lang)
    }

    static TABLE_SCAN_FAILED: [&str; Lang::COUNT] = [
        "扫描失败",                    // zh_cn
        "掃描失敗",                    // zh_tw
        "スキャンに失敗しました",      // ja_jp
        "확인 실패",                   // ko_kr
        "Suche fehlgeschlagen",        // de_de
        "Échec de la recherche",       // fr_fr
        "Error al buscar",             // es_es
        "Falha na verificação",        // pt_br
        "Не удалось выполнить поиск",  // ru_ru
        "Tarama başarısız oldu",       // tr_tr
        "Skanowanie nie powiodło się", // pl_pl
        "Scan failed",                 // en_us
    ];
}

/// SettingsOverlay strings.
pub mod overlay {
    use super::super::{Lang, active, pick};

    pub fn about() -> &'static str {
        pick(&TABLE_ABOUT, active())
    }

    pub fn about_in(lang: Lang) -> &'static str {
        pick(&TABLE_ABOUT, lang)
    }

    static TABLE_ABOUT: [&str; Lang::COUNT] = [
        "关于",        // zh_cn
        "關於",        // zh_tw
        "情報",        // ja_jp
        "정보",        // ko_kr
        "Über",        // de_de
        "À propos",    // fr_fr
        "Acerca de",   // es_es
        "Sobre",       // pt_br
        "О программе", // ru_ru
        "Hakkında",    // tr_tr
        "O programie", // pl_pl
        "About",       // en_us
    ];

    pub fn accessibility() -> &'static str {
        pick(&TABLE_ACCESSIBILITY, active())
    }

    pub fn accessibility_in(lang: Lang) -> &'static str {
        pick(&TABLE_ACCESSIBILITY, lang)
    }

    static TABLE_ACCESSIBILITY: [&str; Lang::COUNT] = [
        "辅助功能",                // zh_cn
        "無障礙",                  // zh_tw
        "アクセシビリティ",        // ja_jp
        "접근성",                  // ko_kr
        "Barrierefreiheit",        // de_de
        "Accessibilité",           // fr_fr
        "Accesibilidad",           // es_es
        "Acessibilidade",          // pt_br
        "Специальные возможности", // ru_ru
        "Erişilebilirlik",         // tr_tr
        "Dostępność",              // pl_pl
        "Accessibility",           // en_us
    ];

    pub fn appearance() -> &'static str {
        pick(&TABLE_APPEARANCE, active())
    }

    pub fn appearance_in(lang: Lang) -> &'static str {
        pick(&TABLE_APPEARANCE, lang)
    }

    static TABLE_APPEARANCE: [&str; Lang::COUNT] = [
        "外观与动效",  // zh_cn
        "外觀",        // zh_tw
        "外観",        // ja_jp
        "외관",        // ko_kr
        "Aussehen",    // de_de
        "Apparence",   // fr_fr
        "Apariencia",  // es_es
        "Aparência",   // pt_br
        "Внешний вид", // ru_ru
        "Görünüm",     // tr_tr
        "Wygląd",      // pl_pl
        "Appearance",  // en_us
    ];

    pub fn audio() -> &'static str {
        pick(&TABLE_AUDIO, active())
    }

    pub fn audio_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUDIO, lang)
    }

    static TABLE_AUDIO: [&str; Lang::COUNT] = [
        "音频",     // zh_cn
        "音效",     // zh_tw
        "サウンド", // ja_jp
        "소리",     // ko_kr
        "Audio",    // de_de
        "Audio",    // fr_fr
        "Audio",    // es_es
        "Áudio",    // pt_br
        "Звук",     // ru_ru
        "Ses",      // tr_tr
        "Dźwięk",   // pl_pl
        "Audio",    // en_us
    ];

    pub fn download() -> &'static str {
        pick(&TABLE_DOWNLOAD, active())
    }

    pub fn download_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOAD, lang)
    }

    static TABLE_DOWNLOAD: [&str; Lang::COUNT] = [
        "下载",           // zh_cn
        "下載",           // zh_tw
        "ダウンロード",   // ja_jp
        "다운로드",       // ko_kr
        "Download",       // de_de
        "Téléchargement", // fr_fr
        "Descarga",       // es_es
        "Download",       // pt_br
        "Загрузка",       // ru_ru
        "İndirme",        // tr_tr
        "Pobieranie",     // pl_pl
        "Download",       // en_us
    ];

    pub fn general() -> &'static str {
        pick(&TABLE_GENERAL, active())
    }

    pub fn general_in(lang: Lang) -> &'static str {
        pick(&TABLE_GENERAL, lang)
    }

    static TABLE_GENERAL: [&str; Lang::COUNT] = [
        "常规",      // zh_cn
        "一般",      // zh_tw
        "一般",      // ja_jp
        "일반",      // ko_kr
        "Allgemein", // de_de
        "Général",   // fr_fr
        "General",   // es_es
        "Geral",     // pt_br
        "Общие",     // ru_ru
        "Genel",     // tr_tr
        "Ogólne",    // pl_pl
        "General",   // en_us
    ];

    pub fn java() -> &'static str {
        pick(&TABLE_JAVA, active())
    }

    pub fn java_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAVA, lang)
    }

    static TABLE_JAVA: [&str; Lang::COUNT] = [
        "Java 虚拟机", // zh_cn
        "Java",        // zh_tw
        "Java",        // ja_jp
        "Java",        // ko_kr
        "Java",        // de_de
        "Java",        // fr_fr
        "Java",        // es_es
        "Java",        // pt_br
        "Java",        // ru_ru
        "Java",        // tr_tr
        "Java",        // pl_pl
        "Java",        // en_us
    ];

    pub fn launch() -> &'static str {
        pick(&TABLE_LAUNCH, active())
    }

    pub fn launch_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAUNCH, lang)
    }

    static TABLE_LAUNCH: [&str; Lang::COUNT] = [
        "启动选项",      // zh_cn
        "啟動",          // zh_tw
        "起動",          // ja_jp
        "실행",          // ko_kr
        "Start",         // de_de
        "Lancement",     // fr_fr
        "Inicio",        // es_es
        "Inicialização", // pt_br
        "Запуск",        // ru_ru
        "Başlatma",      // tr_tr
        "Uruchamianie",  // pl_pl
        "Launch",        // en_us
    ];
}
