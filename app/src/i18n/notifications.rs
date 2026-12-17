// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The notification centre

/// NotificationOverlay strings.
pub mod notification_overlay {
    use super::super::{Lang, active, pick};

    pub fn active_tasks() -> &'static str {
        pick(&TABLE_ACTIVE_TASKS, active())
    }

    pub fn active_tasks_in(lang: Lang) -> &'static str {
        pick(&TABLE_ACTIVE_TASKS, lang)
    }

    static TABLE_ACTIVE_TASKS: [&str; Lang::COUNT] = [
        "进行中的任务",    // zh_cn
        "進行中的工作",    // zh_tw
        "進行中のタスク",  // ja_jp
        "진행 중인 작업",  // ko_kr
        "Aktive Aufgaben", // de_de
        "Tâches actives",  // fr_fr
        "Tareas activas",  // es_es
        "Tarefas ativas",  // pt_br
        "Активные задачи", // ru_ru
        "Etkin görevler",  // tr_tr
        "Aktywne zadania", // pl_pl
        "Active tasks",    // en_us
    ];

    pub fn clear_all() -> &'static str {
        pick(&TABLE_CLEAR_ALL, active())
    }

    pub fn clear_all_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLEAR_ALL, lang)
    }

    static TABLE_CLEAR_ALL: [&str; Lang::COUNT] = [
        "全部清除",         // zh_cn
        "全部清除",         // zh_tw
        "すべて消去",       // ja_jp
        "모두 지우기",      // ko_kr
        "Alle löschen",     // de_de
        "Tout effacer",     // fr_fr
        "Borrar todo",      // es_es
        "Limpar tudo",      // pt_br
        "Очистить всё",     // ru_ru
        "Tümünü temizle",   // tr_tr
        "Wyczyść wszystko", // pl_pl
        "Clear all",        // en_us
    ];

    pub fn history() -> &'static str {
        pick(&TABLE_HISTORY, active())
    }

    pub fn history_in(lang: Lang) -> &'static str {
        pick(&TABLE_HISTORY, lang)
    }

    static TABLE_HISTORY: [&str; Lang::COUNT] = [
        "历史通知",  // zh_cn
        "通知記錄",  // zh_tw
        "履歴",      // ja_jp
        "기록",      // ko_kr
        "Verlauf",   // de_de
        "Historial", // fr_fr
        "Historial", // es_es
        "Histórico", // pt_br
        "История",   // ru_ru
        "Geçmiş",    // tr_tr
        "Historia",  // pl_pl
        "History",   // en_us
    ];

    pub fn in_progress() -> &'static str {
        pick(&TABLE_IN_PROGRESS, active())
    }

    pub fn in_progress_in(lang: Lang) -> &'static str {
        pick(&TABLE_IN_PROGRESS, lang)
    }

    static TABLE_IN_PROGRESS: [&str; Lang::COUNT] = [
        "进行中",         // zh_cn
        "進行中",         // zh_tw
        "進行中",         // ja_jp
        "진행 중",        // ko_kr
        "In Bearbeitung", // de_de
        "En cours",       // fr_fr
        "En curso",       // es_es
        "Em andamento",   // pt_br
        "Выполняется",    // ru_ru
        "Devam ediyor",   // tr_tr
        "W toku",         // pl_pl
        "In progress",    // en_us
    ];

    pub fn no_notifications() -> &'static str {
        pick(&TABLE_NO_NOTIFICATIONS, active())
    }

    pub fn no_notifications_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_NOTIFICATIONS, lang)
    }

    static TABLE_NO_NOTIFICATIONS: [&str; Lang::COUNT] = [
        "暂无通知",                 // zh_cn
        "沒有通知",                 // zh_tw
        "通知はありません",         // ja_jp
        "알림 없음",                // ko_kr
        "Keine Benachrichtigungen", // de_de
        "Aucune notification",      // fr_fr
        "Sin notificaciones",       // es_es
        "Nenhuma notificação",      // pt_br
        "Нет уведомлений",          // ru_ru
        "Bildirim yok",             // tr_tr
        "Brak powiadomień",         // pl_pl
        "No notifications",         // en_us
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
}

/// NotificationText strings.
pub mod notification_text {
    use super::super::{Lang, active, pick};

    pub fn an_update_is_ready_to_install_click_here_to_restart_the_launcher() -> &'static str {
        pick(
            &TABLE_AN_UPDATE_IS_READY_TO_INSTALL_CLICK_HERE_TO_RESTART_THE_LAUNCHER,
            active(),
        )
    }

    pub fn an_update_is_ready_to_install_click_here_to_restart_the_launcher_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_AN_UPDATE_IS_READY_TO_INSTALL_CLICK_HERE_TO_RESTART_THE_LAUNCHER,
            lang,
        )
    }

    static TABLE_AN_UPDATE_IS_READY_TO_INSTALL_CLICK_HERE_TO_RESTART_THE_LAUNCHER: [&str;
        Lang::COUNT] = [
        "已准备好安装更新，点击这里重启启动器！",     // zh_cn
        "已準備好安裝更新，點擊這裡重新啟動啟動器！", // zh_tw
        "アップデートのインストール準備ができました。ここをクリックしてランチャーを再起動してください！", // ja_jp
        "업데이트 설치 준비가 완료되었습니다. 여기를 클릭하여 런처를 다시 시작하세요!", // ko_kr
        "Ein Update kann jetzt installiert werden. Klicke hier, um den Launcher neu zu starten!", // de_de
        "Une mise à jour est prête à être installée. Cliquez ici pour redémarrer le launcher !", // fr_fr
        "Una actualización está lista para instalarse. ¡Haz clic aquí para reiniciar el launcher!", // es_es
        "Uma atualização está pronta para ser instalada. Clique aqui para reiniciar o launcher!", // pt_br
        "Обновление готово к установке. Нажмите здесь, чтобы перезапустить лаунчер!", // ru_ru
        "Bir güncelleme yüklenmeye hazır. Başlatıcıyı yeniden başlatmak için buraya tıklayın!", // tr_tr
        "Aktualizacja jest gotowa do zainstalowania. Kliknij tutaj, aby ponownie uruchomić launcher!", // pl_pl
        "An update is ready to install. Click here to restart the launcher!", // en_us
    ];

    pub fn click_here_to_return_to_first_run_setup() -> &'static str {
        pick(&TABLE_CLICK_HERE_TO_RETURN_TO_FIRST_RUN_SETUP, active())
    }

    pub fn click_here_to_return_to_first_run_setup_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLICK_HERE_TO_RETURN_TO_FIRST_RUN_SETUP, lang)
    }

    static TABLE_CLICK_HERE_TO_RETURN_TO_FIRST_RUN_SETUP: [&str; Lang::COUNT] = [
        "点击这里回到首次启动设置",                                  // zh_cn
        "點擊這裡回到首次啟動設定",                                  // zh_tw
        "ここをクリックして初回セットアップに戻る",                  // ja_jp
        "여기를 클릭하여 첫 실행 설정으로 돌아가기",                 // ko_kr
        "Klicke hier, um zur Ersteinrichtung zurückzukehren",        // de_de
        "Cliquez ici pour revenir à la configuration initiale",      // fr_fr
        "Haz clic aquí para volver a la configuración inicial",      // es_es
        "Clique aqui para voltar à configuração inicial",            // pt_br
        "Нажмите здесь, чтобы вернуться к первоначальной настройке", // ru_ru
        "İlk kuruluma dönmek için buraya tıklayın",                  // tr_tr
        "Kliknij tutaj, aby wrócić do konfiguracji początkowej",     // pl_pl
        "Click here to return to first-run setup",                   // en_us
    ];

    pub fn conic_launcher_has_been_updated_to_version_click_here_to_view_the_release_notes()
    -> &'static str {
        pick(
            &TABLE_CONIC_LAUNCHER_HAS_BEEN_UPDATED_TO_VERSION_CLICK_HERE_TO_VIEW_THE_RELEASE_NOTES,
            active(),
        )
    }

    pub fn conic_launcher_has_been_updated_to_version_click_here_to_view_the_release_notes_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_CONIC_LAUNCHER_HAS_BEEN_UPDATED_TO_VERSION_CLICK_HERE_TO_VIEW_THE_RELEASE_NOTES,
            lang,
        )
    }

    static TABLE_CONIC_LAUNCHER_HAS_BEEN_UPDATED_TO_VERSION_CLICK_HERE_TO_VIEW_THE_RELEASE_NOTES:
        [&str; Lang::COUNT] = [
        "Conic Launcher 已更新到版本：{}。\n\n点击此处查看更新说明！", // zh_cn
        "Conic Launcher 已更新至版本：{}。\n\n點擊此處查看更新說明！", // zh_tw
        "Conic Launcher がバージョン {} に更新されました。\n\nリリースノートを見るにはここをクリックしてください！", // ja_jp
        "Conic Launcher가 버전 {}(으)로 업데이트되었습니다.\n\n여기를 클릭하여 릴리스 노트를 확인하세요!", // ko_kr
        "Conic Launcher wurde auf Version {} aktualisiert.\n\nKlicke hier, um die Versionshinweise anzuzeigen!", // de_de
        "Conic Launcher a été mis à jour vers la version {}.\n\nCliquez ici pour afficher les notes de version !", // fr_fr
        "Conic Launcher se ha actualizado a la versión {}.\n\n¡Haz clic aquí para ver las notas de la versión!", // es_es
        "O Conic Launcher foi atualizado para a versão {}.\n\nClique aqui para ver as notas da versão!", // pt_br
        "Conic Launcher обновлён до версии {}.\n\nНажмите здесь, чтобы посмотреть примечания к выпуску!", // ru_ru
        "Conic Launcher {} sürümüne güncellendi.\n\nSürüm notlarını görüntülemek için buraya tıklayın!", // tr_tr
        "Conic Launcher został zaktualizowany do wersji {}.\n\nKliknij tutaj, aby zobaczyć informacje o wydaniu!", // pl_pl
        "Conic Launcher has been updated to version {}.\n\nClick here to view the release notes!", // en_us
    ];

    pub fn downloading_java() -> &'static str {
        pick(&TABLE_DOWNLOADING_JAVA, active())
    }

    pub fn downloading_java_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_JAVA, lang)
    }

    static TABLE_DOWNLOADING_JAVA: [&str; Lang::COUNT] = [
        "正在下载 Java {} / {}",             // zh_cn
        "正在下載 Java {} / {}",             // zh_tw
        "Java をダウンロード中 {} / {}",     // ja_jp
        "Java 다운로드 중 {} / {}",          // ko_kr
        "Java wird heruntergeladen {} / {}", // de_de
        "Téléchargement de Java {} / {}",    // fr_fr
        "Descargando Java {} / {}",          // es_es
        "Baixando Java {} / {}",             // pt_br
        "Загрузка Java {} / {}",             // ru_ru
        "Java indiriliyor {} / {}",          // tr_tr
        "Pobieranie Javy {} / {}",           // pl_pl
        "Downloading Java {} / {}",          // en_us
    ];

    pub fn downloading_dependencies() -> &'static str {
        pick(&TABLE_DOWNLOADING_DEPENDENCIES, active())
    }

    pub fn downloading_dependencies_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_DEPENDENCIES, lang)
    }

    static TABLE_DOWNLOADING_DEPENDENCIES: [&str; Lang::COUNT] = [
        "正在下载依赖 {} / {}",                          // zh_cn
        "正在下載相依項目 {} / {}",                      // zh_tw
        "依存関係をダウンロード中 {} / {}",              // ja_jp
        "종속성 다운로드 중 {} / {}",                    // ko_kr
        "Abhängigkeiten werden heruntergeladen {} / {}", // de_de
        "Téléchargement des dépendances {} / {}",        // fr_fr
        "Descargando dependencias {} / {}",              // es_es
        "Baixando dependências {} / {}",                 // pt_br
        "Загрузка зависимостей {} / {}",                 // ru_ru
        "Bağımlılıklar indiriliyor {} / {}",             // tr_tr
        "Pobieranie zależności {} / {}",                 // pl_pl
        "Downloading dependencies {} / {}",              // en_us
    ];

    pub fn downloading_game_files() -> &'static str {
        pick(&TABLE_DOWNLOADING_GAME_FILES, active())
    }

    pub fn downloading_game_files_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_GAME_FILES, lang)
    }

    static TABLE_DOWNLOADING_GAME_FILES: [&str; Lang::COUNT] = [
        "正在下载游戏文件 {} / {}",                    // zh_cn
        "正在下載遊戲檔案 {} / {}",                    // zh_tw
        "ゲームファイルをダウンロード中 {} / {}",      // ja_jp
        "게임 파일 다운로드 중 {} / {}",               // ko_kr
        "Spieldateien werden heruntergeladen {} / {}", // de_de
        "Téléchargement des fichiers du jeu {} / {}",  // fr_fr
        "Descargando archivos del juego {} / {}",      // es_es
        "Baixando arquivos do jogo {} / {}",           // pt_br
        "Загрузка файлов игры {} / {}",                // ru_ru
        "Oyun dosyaları indiriliyor {} / {}",          // tr_tr
        "Pobieranie plików gry {} / {}",               // pl_pl
        "Downloading game files {} / {}",              // en_us
    ];

    pub fn downloading_installer() -> &'static str {
        pick(&TABLE_DOWNLOADING_INSTALLER, active())
    }

    pub fn downloading_installer_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_INSTALLER, lang)
    }

    static TABLE_DOWNLOADING_INSTALLER: [&str; Lang::COUNT] = [
        "正在下载 {} 安装器 {} / {}",                // zh_cn
        "正在下載 {} 安裝程式 {} / {}",              // zh_tw
        "{} インストーラーをダウンロード中 {} / {}", // ja_jp
        "{} 설치 프로그램 다운로드 중 {} / {}",      // ko_kr
        "{}-Installer wird heruntergeladen {} / {}", // de_de
        "Téléchargement de l’installeur {} {} / {}", // fr_fr
        "Descargando instalador de {} {} / {}",      // es_es
        "Baixando instalador de {} {} / {}",         // pt_br
        "Загрузка установщика {} {} / {}",           // ru_ru
        "{} yükleyicisi indiriliyor {} / {}",        // tr_tr
        "Pobieranie instalatora {} {} / {}",         // pl_pl
        "Downloading {} installer {} / {}",          // en_us
    ];

    pub fn game_did_not_exit_normally() -> &'static str {
        pick(&TABLE_GAME_DID_NOT_EXIT_NORMALLY, active())
    }

    pub fn game_did_not_exit_normally_in(lang: Lang) -> &'static str {
        pick(&TABLE_GAME_DID_NOT_EXIT_NORMALLY, lang)
    }

    static TABLE_GAME_DID_NOT_EXIT_NORMALLY: [&str; Lang::COUNT] = [
        "游戏未正常退出",                              // zh_cn
        "遊戲未正常結束",                              // zh_tw
        "ゲームが正常に終了しませんでした",            // ja_jp
        "게임이 정상적으로 종료되지 않았습니다",       // ko_kr
        "Das Spiel wurde nicht ordnungsgemäß beendet", // de_de
        "Le jeu ne s'est pas fermé correctement",      // fr_fr
        "El juego no se cerró correctamente",          // es_es
        "O jogo não foi encerrado corretamente",       // pt_br
        "Игра завершилась неправильно",                // ru_ru
        "Oyun düzgün kapanmadı",                       // tr_tr
        "Gra nie zakończyła się prawidłowo",           // pl_pl
        "Game did not exit normally",                  // en_us
    ];

    pub fn minecraft() -> &'static str {
        pick(&TABLE_MINECRAFT, active())
    }

    pub fn minecraft_in(lang: Lang) -> &'static str {
        pick(&TABLE_MINECRAFT, lang)
    }

    static TABLE_MINECRAFT: [&str; Lang::COUNT] = [
        "Minecraft", // zh_cn
        "Minecraft", // zh_tw
        "Minecraft", // ja_jp
        "Minecraft", // ko_kr
        "Minecraft", // de_de
        "Minecraft", // fr_fr
        "Minecraft", // es_es
        "Minecraft", // pt_br
        "Minecraft", // ru_ru
        "Minecraft", // tr_tr
        "Minecraft", // pl_pl
        "Minecraft", // en_us
    ];

    pub fn minecraft_has_been_released_click_here_for_details() -> &'static str {
        pick(
            &TABLE_MINECRAFT_HAS_BEEN_RELEASED_CLICK_HERE_FOR_DETAILS,
            active(),
        )
    }

    pub fn minecraft_has_been_released_click_here_for_details_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_MINECRAFT_HAS_BEEN_RELEASED_CLICK_HERE_FOR_DETAILS,
            lang,
        )
    }

    static TABLE_MINECRAFT_HAS_BEEN_RELEASED_CLICK_HERE_FOR_DETAILS: [&str; Lang::COUNT] = [
        "Minecraft {} 已发布，点击此处查看详细信息", // zh_cn
        "Minecraft {} 已發布，點擊此處查看詳細資訊", // zh_tw
        "Minecraft {} がリリースされました。ここをクリックして詳細を表示", // ja_jp
        "Minecraft {}이(가) 출시되었습니다. 여기를 클릭하여 자세히 보기", // ko_kr
        "Minecraft {} wurde veröffentlicht. Klicke hier für Details", // de_de
        "Minecraft {} est sorti. Cliquez ici pour plus de détails", // fr_fr
        "Minecraft {} se ha publicado. Haz clic aquí para ver los detalles", // es_es
        "Minecraft {} foi lançado. Clique aqui para ver os detalhes", // pt_br
        "Minecraft {} вышел. Нажмите здесь, чтобы узнать подробности", // ru_ru
        "Minecraft {} yayınlandı. Ayrıntılar için buraya tıklayın", // tr_tr
        "Minecraft {} został wydany. Kliknij tutaj, aby zobaczyć szczegóły", // pl_pl
        "Minecraft {} has been released. Click here for details", // en_us
    ];

    pub fn task_failed() -> &'static str {
        pick(&TABLE_TASK_FAILED, active())
    }

    pub fn task_failed_in(lang: Lang) -> &'static str {
        pick(&TABLE_TASK_FAILED, lang)
    }

    static TABLE_TASK_FAILED: [&str; Lang::COUNT] = [
        "任务失败：{}",                 // zh_cn
        "工作失敗：{}",                 // zh_tw
        "タスクに失敗しました: {}",     // ja_jp
        "작업 실패: {}",                // ko_kr
        "Aufgabe fehlgeschlagen: {}",   // de_de
        "Échec de la tâche : {}",       // fr_fr
        "Tarea fallida: {}",            // es_es
        "Tarefa falhou: {}",            // pt_br
        "Задача не выполнена: {}",      // ru_ru
        "Görev başarısız: {}",          // tr_tr
        "Zadanie nie powiodło się: {}", // pl_pl
        "Task failed: {}",              // en_us
    ];

    pub fn the_task_finished() -> &'static str {
        pick(&TABLE_THE_TASK_FINISHED, active())
    }

    pub fn the_task_finished_in(lang: Lang) -> &'static str {
        pick(&TABLE_THE_TASK_FINISHED, lang)
    }

    static TABLE_THE_TASK_FINISHED: [&str; Lang::COUNT] = [
        "任务已完成",                      // zh_cn
        "工作已完成",                      // zh_tw
        "タスクが完了しました",            // ja_jp
        "작업이 완료되었습니다",           // ko_kr
        "Die Aufgabe wurde abgeschlossen", // de_de
        "La tâche est terminée",           // fr_fr
        "La tarea terminó",                // es_es
        "A tarefa foi concluída",          // pt_br
        "Задача завершена",                // ru_ru
        "Görev tamamlandı",                // tr_tr
        "Zadanie ukończone",               // pl_pl
        "The task finished",               // en_us
    ];

    pub fn working() -> &'static str {
        pick(&TABLE_WORKING, active())
    }

    pub fn working_in(lang: Lang) -> &'static str {
        pick(&TABLE_WORKING, lang)
    }

    static TABLE_WORKING: [&str; Lang::COUNT] = [
        "处理中",              // zh_cn
        "處理中",              // zh_tw
        "処理中",              // ja_jp
        "작업 중",             // ko_kr
        "Wird bearbeitet",     // de_de
        "Traitement en cours", // fr_fr
        "Trabajando",          // es_es
        "Processando",         // pt_br
        "Выполняется",         // ru_ru
        "Çalışıyor",           // tr_tr
        "Praca w toku",        // pl_pl
        "Working",             // en_us
    ];

    pub fn value() -> &'static str {
        pick(&TABLE_VALUE, active())
    }

    pub fn value_in(lang: Lang) -> &'static str {
        pick(&TABLE_VALUE, lang)
    }

    static TABLE_VALUE: [&str; Lang::COUNT] = [
        "{}", // zh_cn
        "{}", // zh_tw
        "{}", // ja_jp
        "{}", // ko_kr
        "{}", // de_de
        "{}", // fr_fr
        "{}", // es_es
        "{}", // pt_br
        "{}", // ru_ru
        "{}", // tr_tr
        "{}", // pl_pl
        "{}", // en_us
    ];

    pub fn downloaded_click_here_to_view() -> &'static str {
        pick(&TABLE_DOWNLOADED_CLICK_HERE_TO_VIEW, active())
    }

    pub fn downloaded_click_here_to_view_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADED_CLICK_HERE_TO_VIEW, lang)
    }

    static TABLE_DOWNLOADED_CLICK_HERE_TO_VIEW: [&str; Lang::COUNT] = [
        "{} 已下载。点击此处查看",                                 // zh_cn
        "{} 已下載。點擊此處查看",                                 // zh_tw
        "{} をダウンロードしました。ここをクリックして表示",       // ja_jp
        "{} 다운로드 완료. 여기를 클릭하여 보기",                  // ko_kr
        "{} wurde heruntergeladen. Klicke hier, um es anzuzeigen", // de_de
        "{} a été téléchargé. Cliquez ici pour l'afficher",        // fr_fr
        "{} se ha descargado. Haz clic aquí para verlo",           // es_es
        "{} foi baixado. Clique aqui para ver",                    // pt_br
        "{} загружено. Нажмите здесь, чтобы посмотреть",           // ru_ru
        "{} indirildi. Görüntülemek için buraya tıklayın",         // tr_tr
        "{} zostało pobrane. Kliknij tutaj, aby wyświetlić",       // pl_pl
        "{} downloaded. Click here to view",                       // en_us
    ];

    pub fn installed() -> &'static str {
        pick(&TABLE_INSTALLED, active())
    }

    pub fn installed_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALLED, lang)
    }

    static TABLE_INSTALLED: [&str; Lang::COUNT] = [
        "{} 已安装",                 // zh_cn
        "{} 已安裝",                 // zh_tw
        "{} をインストールしました", // ja_jp
        "{} 설치 완료",              // ko_kr
        "{} wurde installiert",      // de_de
        "{} a été installé",         // fr_fr
        "{} se ha instalado",        // es_es
        "{} foi instalado",          // pt_br
        "{} установлено",            // ru_ru
        "{} kuruldu",                // tr_tr
        "{} zostało zainstalowane",  // pl_pl
        "{} installed",              // en_us
    ];

    pub fn installed_click_here_to_view() -> &'static str {
        pick(&TABLE_INSTALLED_CLICK_HERE_TO_VIEW, active())
    }

    pub fn installed_click_here_to_view_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALLED_CLICK_HERE_TO_VIEW, lang)
    }

    static TABLE_INSTALLED_CLICK_HERE_TO_VIEW: [&str; Lang::COUNT] = [
        "{} 已安装。点击此处查看",                                 // zh_cn
        "{} 已安裝。點擊此處查看",                                 // zh_tw
        "{} をインストールしました。ここをクリックして表示",       // ja_jp
        "{} 설치 완료. 여기를 클릭하여 보기",                      // ko_kr
        "{} wurde installiert. Klicke hier, um es anzuzeigen",     // de_de
        "{} a été installé. Cliquez ici pour l'afficher",          // fr_fr
        "{} se ha instalado. Haz clic aquí para verlo",            // es_es
        "{} foi instalado. Clique aqui para ver",                  // pt_br
        "{} установлено. Нажмите здесь, чтобы посмотреть",         // ru_ru
        "{} kuruldu. Görüntülemek için buraya tıklayın",           // tr_tr
        "{} zostało zainstalowane. Kliknij tutaj, aby wyświetlić", // pl_pl
        "{} installed. Click here to view",                        // en_us
    ];

    pub fn seems_to_have_crashed_click_here_to_view_the_crash_report() -> &'static str {
        pick(
            &TABLE_SEEMS_TO_HAVE_CRASHED_CLICK_HERE_TO_VIEW_THE_CRASH_REPORT,
            active(),
        )
    }

    pub fn seems_to_have_crashed_click_here_to_view_the_crash_report_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_SEEMS_TO_HAVE_CRASHED_CLICK_HERE_TO_VIEW_THE_CRASH_REPORT,
            lang,
        )
    }

    static TABLE_SEEMS_TO_HAVE_CRASHED_CLICK_HERE_TO_VIEW_THE_CRASH_REPORT: [&str; Lang::COUNT] = [
        "{} 似乎发生了崩溃，点击此处查看崩溃报告", // zh_cn
        "{} 似乎發生了崩潰，點擊此處查看崩潰報告", // zh_tw
        "{} がクラッシュしたようです。ここをクリックしてクラッシュレポートを表示", // ja_jp
        "{}이(가) 충돌한 것 같습니다. 여기를 클릭하여 충돌 보고서 보기", // ko_kr
        "{} ist vermutlich abgestürzt. Klicke hier, um den Absturzbericht anzuzeigen", // de_de
        "{} semble avoir planté. Cliquez ici pour afficher le rapport de plantage", // fr_fr
        "{} parece haberse bloqueado. Haz clic aquí para ver el informe de bloqueo", // es_es
        "{} parece ter travado. Clique aqui para ver o relatório de falha", // pt_br
        "{}, похоже, завершилась сбоем. Нажмите здесь, чтобы открыть отчёт о сбое", // ru_ru
        "{} çökmüş görünüyor. Çökme raporunu görüntülemek için buraya tıklayın", // tr_tr
        "Wygląda na to, że {} uległa awarii. Kliknij tutaj, aby zobaczyć raport o awarii", // pl_pl
        "{} seems to have crashed. Click here to view the crash report", // en_us
    ];
}
