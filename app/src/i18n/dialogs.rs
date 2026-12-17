// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The confirmations and the two install dialogs

/// ConfirmCancelTask strings.
pub mod confirm_cancel_task {
    use super::super::{Lang, active, pick};

    pub fn it_has_been_running_for_a_while_stopping_it_may_leave_unfinished_files_or_a_half_created_instance()
    -> &'static str {
        pick(&TABLE_IT_HAS_BEEN_RUNNING_FOR_A_WHILE_STOPPING_IT_MAY_LEAVE_UNFINISHED_FILES_OR_A_HALF_CREATED_INSTANCE, active())
    }

    pub fn it_has_been_running_for_a_while_stopping_it_may_leave_unfinished_files_or_a_half_created_instance_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_IT_HAS_BEEN_RUNNING_FOR_A_WHILE_STOPPING_IT_MAY_LEAVE_UNFINISHED_FILES_OR_A_HALF_CREATED_INSTANCE, lang)
    }

    static TABLE_IT_HAS_BEEN_RUNNING_FOR_A_WHILE_STOPPING_IT_MAY_LEAVE_UNFINISHED_FILES_OR_A_HALF_CREATED_INSTANCE: [&str; Lang::COUNT] = [
        "任务已经运行了一段时间。终止后可能留下未完成的文件或半创建的实例。", // zh_cn
        "任務已經執行了一段時間。終止後可能留下未完成的檔案或半建立的執行個體。", // zh_tw
        "しばらく実行されています。停止すると、未完了のファイルや中途半端に作成されたインスタンスが残る可能性があります。", // ja_jp
        "한동안 실행 중입니다. 중지하면 미완성 파일이나 일부만 생성된 인스턴스가 남을 수 있습니다.", // ko_kr
        "Die Aufgabe läuft bereits eine Weile. Beim Beenden können unfertige Dateien oder eine halb erstellte Instanz zurückbleiben.", // de_de
        "Cette tâche s'exécute depuis un moment. L'arrêter peut laisser des fichiers inachevés ou une instance partiellement créée.", // fr_fr
        "La tarea lleva un tiempo en ejecución. Detenerla puede dejar archivos incompletos o una instancia a medio crear.", // es_es
        "A tarefa está em execução há algum tempo. Pará-la pode deixar arquivos incompletos ou uma instância parcialmente criada.", // pt_br
        "Задача выполняется уже некоторое время. При остановке могут остаться незавершённые файлы или частично созданный экземпляр.", // ru_ru
        "Görev bir süredir çalışıyor. Durdurmak, tamamlanmamış dosyalar veya yarım oluşturulmuş bir örnek bırakabilir.", // tr_tr
        "Zadanie działa już od pewnego czasu. Zatrzymanie go może pozostawić nieukończone pliki lub częściowo utworzoną instancję.", // pl_pl
        "It has been running for a while. Stopping it may leave unfinished files or a half-created instance.", // en_us
    ];

    pub fn keep_waiting() -> &'static str {
        pick(&TABLE_KEEP_WAITING, active())
    }

    pub fn keep_waiting_in(lang: Lang) -> &'static str {
        pick(&TABLE_KEEP_WAITING, lang)
    }

    static TABLE_KEEP_WAITING: [&str; Lang::COUNT] = [
        "继续等待",             // zh_cn
        "繼續等待",             // zh_tw
        "待機を続ける",         // ja_jp
        "계속 기다리기",        // ko_kr
        "Weiter warten",        // de_de
        "Continuer d'attendre", // fr_fr
        "Seguir esperando",     // es_es
        "Continuar esperando",  // pt_br
        "Продолжить ожидание",  // ru_ru
        "Beklemeye devam et",   // tr_tr
        "Czekaj dalej",         // pl_pl
        "Keep waiting",         // en_us
    ];

    pub fn stop_task() -> &'static str {
        pick(&TABLE_STOP_TASK, active())
    }

    pub fn stop_task_in(lang: Lang) -> &'static str {
        pick(&TABLE_STOP_TASK, lang)
    }

    static TABLE_STOP_TASK: [&str; Lang::COUNT] = [
        "终止任务",          // zh_cn
        "終止任務",          // zh_tw
        "タスクを停止",      // ja_jp
        "작업 중지",         // ko_kr
        "Aufgabe beenden",   // de_de
        "Arrêter la tâche",  // fr_fr
        "Detener tarea",     // es_es
        "Parar tarefa",      // pt_br
        "Остановить задачу", // ru_ru
        "Görevi durdur",     // tr_tr
        "Zatrzymaj zadanie", // pl_pl
        "Stop task",         // en_us
    ];

    pub fn stop_the_task() -> &'static str {
        pick(&TABLE_STOP_THE_TASK, active())
    }

    pub fn stop_the_task_in(lang: Lang) -> &'static str {
        pick(&TABLE_STOP_THE_TASK, lang)
    }

    static TABLE_STOP_THE_TASK: [&str; Lang::COUNT] = [
        "终止任务「{}」？",              // zh_cn
        "終止任務「{}」？",              // zh_tw
        "タスク「{}」を停止しますか？",  // ja_jp
        "작업「{}」을 중지할까요?",      // ko_kr
        "Aufgabe „{}“ beenden?",         // de_de
        "Arrêter la tâche « {} » ?",     // fr_fr
        "¿Detener la tarea «{}»?",       // es_es
        "Parar a tarefa «{}»?",          // pt_br
        "Остановить задачу «{}»?",       // ru_ru
        "\"{}\" görevi durdurulsun mu?", // tr_tr
        "Zatrzymać zadanie „{}”?",       // pl_pl
        "Stop the task「{}」?",          // en_us
    ];
}

/// ConfirmDeleteAccount strings.
pub mod confirm_delete_account {
    use super::super::{Lang, active, pick};

    pub fn confirm_delete() -> &'static str {
        pick(&TABLE_CONFIRM_DELETE, active())
    }

    pub fn confirm_delete_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONFIRM_DELETE, lang)
    }

    static TABLE_CONFIRM_DELETE: [&str; Lang::COUNT] = [
        "确认删除",                 // zh_cn
        "確認刪除",                 // zh_tw
        "削除する",                 // ja_jp
        "삭제 확인",                // ko_kr
        "Löschen bestätigen",       // de_de
        "Confirmer la suppression", // fr_fr
        "Confirmar eliminación",    // es_es
        "Confirmar exclusão",       // pt_br
        "Подтвердить удаление",     // ru_ru
        "Silmeyi onayla",           // tr_tr
        "Potwierdź usunięcie",      // pl_pl
        "Confirm delete",           // en_us
    ];

    pub fn delete_the_account() -> &'static str {
        pick(&TABLE_DELETE_THE_ACCOUNT, active())
    }

    pub fn delete_the_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_DELETE_THE_ACCOUNT, lang)
    }

    static TABLE_DELETE_THE_ACCOUNT: [&str; Lang::COUNT] = [
        "是否确认删除档案「{}」？",         // zh_cn
        "是否確認刪除檔案「{}」？",         // zh_tw
        "アカウント「{}」を削除しますか？", // ja_jp
        "계정 「{}」을(를) 삭제할까요?",    // ko_kr
        "Konto「{}」löschen?",              // de_de
        "Supprimer le compte「{}」?",       // fr_fr
        "¿Eliminar la cuenta「{}」?",       // es_es
        "Excluir a conta「{}」?",           // pt_br
        "Удалить аккаунт「{}」?",           // ru_ru
        "「{}」hesabı silinsin mi?",        // tr_tr
        "Usunąć konto「{}」?",              // pl_pl
        "Delete the account「{}」?",        // en_us
    ];

    pub fn the_locally_stored_credentials_will_be_removed_the_account_itself_is_not_affected()
    -> &'static str {
        pick(&TABLE_THE_LOCALLY_STORED_CREDENTIALS_WILL_BE_REMOVED_THE_ACCOUNT_ITSELF_IS_NOT_AFFECTED, active())
    }

    pub fn the_locally_stored_credentials_will_be_removed_the_account_itself_is_not_affected_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_THE_LOCALLY_STORED_CREDENTIALS_WILL_BE_REMOVED_THE_ACCOUNT_ITSELF_IS_NOT_AFFECTED, lang)
    }

    static TABLE_THE_LOCALLY_STORED_CREDENTIALS_WILL_BE_REMOVED_THE_ACCOUNT_ITSELF_IS_NOT_AFFECTED: [&str; Lang::COUNT] = [
        "此操作将移除本地存储的帐户凭证，但不会影响该帐户本身", // zh_cn
        "此操作將移除本地儲存的帳戶憑證，但不會影響該帳戶本身", // zh_tw
        "ローカルに保存された資格情報を削除します。アカウント自体には影響しません", // ja_jp
        "로컬에 저장된 자격 증명이 제거됩니다. 계정 자체에는 영향이 없습니다", // ko_kr
        "Die lokal gespeicherten Anmeldedaten werden entfernt. Das Konto selbst bleibt unberührt", // de_de
        "Les identifiants stockés localement seront supprimés. Le compte lui-même n'est pas affecté", // fr_fr
        "Se eliminarán las credenciales guardadas localmente. La cuenta en sí no se ve afectada", // es_es
        "As credenciais armazenadas localmente serão removidas. A conta em si não é afetada", // pt_br
        "Локально сохранённые учётные данные будут удалены. Сам аккаунт не затрагивается", // ru_ru
        "Yerel olarak saklanan kimlik bilgileri kaldırılır. Hesabın kendisi etkilenmez", // tr_tr
        "Lokalnie zapisane dane logowania zostaną usunięte. Samo konto nie zostanie zmienione", // pl_pl
        "The locally stored credentials will be removed. The account itself is not affected", // en_us
    ];

    pub fn wait_a_moment() -> &'static str {
        pick(&TABLE_WAIT_A_MOMENT, active())
    }

    pub fn wait_a_moment_in(lang: Lang) -> &'static str {
        pick(&TABLE_WAIT_A_MOMENT, lang)
    }

    static TABLE_WAIT_A_MOMENT: [&str; Lang::COUNT] = [
        "稍等一下…",             // zh_cn
        "稍等一下…",             // zh_tw
        "少々お待ちください…",   // ja_jp
        "잠시만 기다려 주세요…", // ko_kr
        "Einen Moment…",         // de_de
        "Un instant…",           // fr_fr
        "Un momento…",           // es_es
        "Um momento…",           // pt_br
        "Подождите…",            // ru_ru
        "Bir saniye…",           // tr_tr
        "Chwileczkę…",           // pl_pl
        "Wait a moment…",        // en_us
    ];
}

/// ConfirmDeleteInstance strings.
pub mod confirm_delete_instance {
    use super::super::{Lang, active, pick};

    pub fn cancel() -> &'static str {
        pick(&TABLE_CANCEL, active())
    }

    pub fn cancel_in(lang: Lang) -> &'static str {
        pick(&TABLE_CANCEL, lang)
    }

    static TABLE_CANCEL: [&str; Lang::COUNT] = [
        "取消",       // zh_cn
        "取消",       // zh_tw
        "キャンセル", // ja_jp
        "취소",       // ko_kr
        "Abbrechen",  // de_de
        "Annuler",    // fr_fr
        "Cancelar",   // es_es
        "Cancelar",   // pt_br
        "Отмена",     // ru_ru
        "İptal",      // tr_tr
        "Anuluj",     // pl_pl
        "Cancel",     // en_us
    ];

    pub fn confirm_delete_instance() -> &'static str {
        pick(&TABLE_CONFIRM_DELETE_INSTANCE, active())
    }

    pub fn confirm_delete_instance_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONFIRM_DELETE_INSTANCE, lang)
    }

    static TABLE_CONFIRM_DELETE_INSTANCE: [&str; Lang::COUNT] = [
        "是否确认删除此实例？实例下存档、资源包、Mod 等文件也将永久丢失 (真的很久！)", // zh_cn
        "是否確認刪除此實例？實例下存檔、資源包、Mod 等檔案也將永久遺失 (真的很久！)", // zh_tw
        "このインスタンスを削除してもよろしいですか？セーブデータ、リソースパック、Mod などのファイルも完全に失われます（本当に長い！）", // ja_jp
        "이 인스턴스를 삭제하시겠습니까? 세이브 데이터, 리소스 팩, 모드 등의 파일도 영구적으로 사라집니다 (정말 오래 걸립니다!)", // ko_kr
        "Möchtest du diese Instanz wirklich löschen? Speicherstände, Ressourcenpakete, Mods und die anderen Dateien der Instanz gehen dabei dauerhaft verloren (das dauert wirklich lange!)", // de_de
        "Voulez-vous vraiment supprimer cette instance ? Les sauvegardes, les packs de ressources, les mods et les autres fichiers de l'instance seront définitivement perdus (cela prend vraiment du temps !)", // fr_fr
        "¿Seguro que quieres eliminar esta instancia? Las partidas, los paquetes de recursos, los mods y los demás archivos de la instancia se perderán para siempre (¡de verdad tarda mucho!)", // es_es
        "Tem certeza de que deseja excluir esta instância? Saves, pacotes de recursos, mods e os demais arquivos da instância serão perdidos para sempre (demora mesmo!)", // pt_br
        "Вы уверены, что хотите удалить этот экземпляр? Сохранения, ресурспаки, моды и остальные файлы экземпляра будут потеряны навсегда (это действительно долго!)", // ru_ru
        "Bu örneği silmek istediğinizden emin misiniz? Örnek altındaki kayıtlar, kaynak paketleri, modlar ve diğer dosyalar da kalıcı olarak kaybolacak (gerçekten çok uzun sürüyor!)", // tr_tr
        "Czy na pewno chcesz usunąć tę instancję? Zapisy, paczki zasobów, mody i pozostałe pliki instancji również zostaną trwale utracone (to naprawdę potrwa!)", // pl_pl
        "Are you sure you want to delete this instance? Saves, resource packs, mods and the other files under it will be lost permanently (it really does take a while!)", // en_us
    ];

    pub fn play_time_label() -> &'static str {
        pick(&TABLE_PLAY_TIME_LABEL, active())
    }

    pub fn play_time_label_in(lang: Lang) -> &'static str {
        pick(&TABLE_PLAY_TIME_LABEL, lang)
    }

    static TABLE_PLAY_TIME_LABEL: [&str; Lang::COUNT] = [
        "游戏时间：",        // zh_cn
        "遊戲時間：",        // zh_tw
        "プレイ時間：",      // ja_jp
        "플레이 시간:",      // ko_kr
        "Spielzeit: ",       // de_de
        "Temps de jeu : ",   // fr_fr
        "Tiempo de juego: ", // es_es
        "Tempo de jogo: ",   // pt_br
        "Время игры: ",      // ru_ru
        "Oynama süresi: ",   // tr_tr
        "Czas gry: ",        // pl_pl
        "Play time: ",       // en_us
    ];

    pub fn confirm_delete() -> &'static str {
        pick(&TABLE_CONFIRM_DELETE, active())
    }

    pub fn confirm_delete_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONFIRM_DELETE, lang)
    }

    static TABLE_CONFIRM_DELETE: [&str; Lang::COUNT] = [
        "确认删除",                 // zh_cn
        "確認刪除",                 // zh_tw
        "削除を確認",               // ja_jp
        "삭제 확인",                // ko_kr
        "Löschen bestätigen",       // de_de
        "Confirmer la suppression", // fr_fr
        "Confirmar eliminación",    // es_es
        "Confirmar exclusão",       // pt_br
        "Подтвердить удаление",     // ru_ru
        "Silmeyi onayla",           // tr_tr
        "Potwierdź usunięcie",      // pl_pl
        "Confirm delete",           // en_us
    ];
}

/// ConfirmDeleteSave strings.
pub mod confirm_delete_save {
    use super::super::{Lang, active, pick};

    pub fn delete_save_warning() -> &'static str {
        pick(&TABLE_DELETE_SAVE_WARNING, active())
    }

    pub fn delete_save_warning_in(lang: Lang) -> &'static str {
        pick(&TABLE_DELETE_SAVE_WARNING, lang)
    }

    static TABLE_DELETE_SAVE_WARNING: [&str; Lang::COUNT] = [
        "存档文件夹将永久删除，这是最后的反悔机会", // zh_cn
        "存檔資料夾將永久刪除，這是最後的反悔機會", // zh_tw
        "セーブフォルダは完全に削除されます。これは最後の一度です", // ja_jp
        "세이브 폴더가 영구적으로 삭제됩니다. 마지막으로 취소할 수 있는 기회입니다", // ko_kr
        "Der Speicherordner wird endgültig gelöscht — dies ist deine letzte Chance, es dir anders zu überlegen", // de_de
        "Le dossier de sauvegarde sera définitivement supprimé — c'est ta dernière chance de changer d'avis", // fr_fr
        "La carpeta de la partida se eliminará de forma permanente: esta es tu última oportunidad de arrepentirte", // es_es
        "A pasta do salvamento será excluída permanentemente — esta é sua última chance de mudar de ideia", // pt_br
        "Папка сохранения будет удалена безвозвратно — это последняя возможность передумать", // ru_ru
        "Kayıt klasörü kalıcı olarak silinecek — fikrini değiştirmek için son şansın", // tr_tr
        "Folder zapisu zostanie trwale usunięty — to ostatnia szansa na zmianę zdania", // pl_pl
        "The save folder will be deleted permanently — this is your last chance to change your mind", // en_us
    ];

    pub fn confirm_delete_save() -> &'static str {
        pick(&TABLE_CONFIRM_DELETE_SAVE, active())
    }

    pub fn confirm_delete_save_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONFIRM_DELETE_SAVE, lang)
    }

    static TABLE_CONFIRM_DELETE_SAVE: [&str; Lang::COUNT] = [
        "是否确认删除存档「{}」？",                 // zh_cn
        "是否確認刪除存檔「{}」？",                 // zh_tw
        "セーブ「{}」を削除してもよろしいですか？", // ja_jp
        "세ave 「{}」을(를) 삭제할까요?",           // ko_kr
        "Speicherstand „{}“ löschen?",              // de_de
        "Supprimer la sauvegarde « {} » ?",         // fr_fr
        "¿Eliminar la partida «{}»?",               // es_es
        "Excluir o salvamento “{}”?",               // pt_br
        "Удалить сохранение «{}»?",                 // ru_ru
        "“{}” kaydı silinsin mi?",                  // tr_tr
        "Usunąć zapis „{}”?",                       // pl_pl
        "Delete the save “{}”?",                    // en_us
    ];

    pub fn confirm_delete() -> &'static str {
        pick(&TABLE_CONFIRM_DELETE, active())
    }

    pub fn confirm_delete_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONFIRM_DELETE, lang)
    }

    static TABLE_CONFIRM_DELETE: [&str; Lang::COUNT] = [
        "确认删除",                 // zh_cn
        "確認刪除",                 // zh_tw
        "削除する",                 // ja_jp
        "삭제 확인",                // ko_kr
        "Löschen bestätigen",       // de_de
        "Confirmer la suppression", // fr_fr
        "Confirmar el borrado",     // es_es
        "Confirmar exclusão",       // pt_br
        "Подтвердить удаление",     // ru_ru
        "Silmeyi onayla",           // tr_tr
        "Potwierdź usunięcie",      // pl_pl
        "Confirm delete",           // en_us
    ];

    pub fn wait_a_moment() -> &'static str {
        pick(&TABLE_WAIT_A_MOMENT, active())
    }

    pub fn wait_a_moment_in(lang: Lang) -> &'static str {
        pick(&TABLE_WAIT_A_MOMENT, lang)
    }

    static TABLE_WAIT_A_MOMENT: [&str; Lang::COUNT] = [
        "稍等一下...",         // zh_cn
        "稍等一下...",         // zh_tw
        "少しだけ待って…",     // ja_jp
        "잠시만 기다려요…",    // ko_kr
        "Warte kurz…",         // de_de
        "Attends un instant…", // fr_fr
        "Espera un momento…",  // es_es
        "Espere um momento…",  // pt_br
        "Подождите…",          // ru_ru
        "Biraz bekle…",        // tr_tr
        "Chwilka…",            // pl_pl
        "Wait a moment…",      // en_us
    ];
}

/// ConfirmQuitApp strings.
pub mod confirm_quit_app {
    use super::super::{Lang, active, pick};

    pub fn last_chance() -> &'static str {
        pick(&TABLE_LAST_CHANCE, active())
    }

    pub fn last_chance_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAST_CHANCE, lang)
    }

    static TABLE_LAST_CHANCE: [&str; Lang::COUNT] = [
        "最后的反悔机会",                                          // zh_cn
        "最後的反悔機會",                                          // zh_tw
        "これは最後の一度です",                                    // ja_jp
        "마지막으로 취소할 수 있는 기회입니다",                    // ko_kr
        "Das ist deine letzte Chance, es dir anders zu überlegen", // de_de
        "C'est ta dernière chance de changer d'avis",              // fr_fr
        "Esta es tu última oportunidad de arrepentirte",           // es_es
        "Esta é sua última chance de mudar de ideia",              // pt_br
        "Это последняя возможность передумать",                    // ru_ru
        "Fikrini değiştirmek için son şansın",                     // tr_tr
        "To ostatnia szansa na zmianę zdania",                     // pl_pl
        "This is your last chance to change your mind",            // en_us
    ];

    pub fn confirm_quit() -> &'static str {
        pick(&TABLE_CONFIRM_QUIT, active())
    }

    pub fn confirm_quit_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONFIRM_QUIT, lang)
    }

    static TABLE_CONFIRM_QUIT: [&str; Lang::COUNT] = [
        "正在进行的任务将被中止，你确定要退出吗？", // zh_cn
        "正在進行的任務將被中止，你確定要退出嗎？", // zh_tw
        "実行中のタスクは中止されます。終了してもよろしいですか？", // ja_jp
        "진행 중인 작업이 중단됩니다. 종료하시겠습니까?", // ko_kr
        "Die laufende Aufgabe wird abgebrochen. Willst du das wirklich beenden?", // de_de
        "La tâche en cours sera interrompue. Es-tu sûr de vouloir quitter ?", // fr_fr
        "La tarea en curso se interrumpirá. ¿Seguro que quieres salir?", // es_es
        "A tarefa em andamento será interrompida. Tem certeza de que deseja sair?", // pt_br
        "Текущая задача будет прервана. Вы уверены, что хотите выйти?", // ru_ru
        "Devam eden görev iptal edilecek. Çıkmak istediğinizden emin misiniz?", // tr_tr
        "Trwające zadanie zostanie przerwane. Czy na pewno chcesz wyjść?", // pl_pl
        "The task in progress will be aborted. Are you sure you want to quit?", // en_us
    ];

    pub fn wait_a_moment() -> &'static str {
        pick(&TABLE_WAIT_A_MOMENT, active())
    }

    pub fn wait_a_moment_in(lang: Lang) -> &'static str {
        pick(&TABLE_WAIT_A_MOMENT, lang)
    }

    static TABLE_WAIT_A_MOMENT: [&str; Lang::COUNT] = [
        "稍等一下...",         // zh_cn
        "稍等一下...",         // zh_tw
        "少しだけ待って…",     // ja_jp
        "잠시만 기다려요…",    // ko_kr
        "Warte kurz…",         // de_de
        "Attends un instant…", // fr_fr
        "Espera un momento…",  // es_es
        "Espere um momento…",  // pt_br
        "Подождите…",          // ru_ru
        "Biraz bekle…",        // tr_tr
        "Chwilka…",            // pl_pl
        "Wait a moment…",      // en_us
    ];

    pub fn let_me_out() -> &'static str {
        pick(&TABLE_LET_ME_OUT, active())
    }

    pub fn let_me_out_in(lang: Lang) -> &'static str {
        pick(&TABLE_LET_ME_OUT, lang)
    }

    static TABLE_LET_ME_OUT: [&str; Lang::COUNT] = [
        "让我出去！",           // zh_cn
        "讓我出去！",           // zh_tw
        "閉じさせて！",         // ja_jp
        "나가게 해 주세요!",    // ko_kr
        "Lass mich raus!",      // de_de
        "Laissez-moi sortir !", // fr_fr
        "¡Déjame salir!",       // es_es
        "Me deixa sair!",       // pt_br
        "Выпустите меня!",      // ru_ru
        "Beni çıkar!",          // tr_tr
        "Wypuśćcie mnie!",      // pl_pl
        "Let me out!",          // en_us
    ];
}

/// ConfirmStopGame strings.
pub mod confirm_stop_game {
    use super::super::{Lang, active, pick};

    pub fn keep_playing() -> &'static str {
        pick(&TABLE_KEEP_PLAYING, active())
    }

    pub fn keep_playing_in(lang: Lang) -> &'static str {
        pick(&TABLE_KEEP_PLAYING, lang)
    }

    static TABLE_KEEP_PLAYING: [&str; Lang::COUNT] = [
        "继续游戏",          // zh_cn
        "繼續遊戲",          // zh_tw
        "ゲームを続ける",    // ja_jp
        "계속 플레이",       // ko_kr
        "Weiterspielen",     // de_de
        "Continuer à jouer", // fr_fr
        "Seguir jugando",    // es_es
        "Continuar jogando", // pt_br
        "Продолжить игру",   // ru_ru
        "Oynamaya devam et", // tr_tr
        "Kontynuuj grę",     // pl_pl
        "Keep playing",      // en_us
    ];

    pub fn stop_game() -> &'static str {
        pick(&TABLE_STOP_GAME, active())
    }

    pub fn stop_game_in(lang: Lang) -> &'static str {
        pick(&TABLE_STOP_GAME, lang)
    }

    static TABLE_STOP_GAME: [&str; Lang::COUNT] = [
        "停止游戏",        // zh_cn
        "停止遊戲",        // zh_tw
        "ゲームを停止",    // ja_jp
        "게임 중지",       // ko_kr
        "Spiel beenden",   // de_de
        "Arrêter le jeu",  // fr_fr
        "Detener juego",   // es_es
        "Parar jogo",      // pt_br
        "Остановить игру", // ru_ru
        "Oyunu durdur",    // tr_tr
        "Zatrzymaj grę",   // pl_pl
        "Stop game",       // en_us
    ];

    pub fn stop_the_running_game() -> &'static str {
        pick(&TABLE_STOP_THE_RUNNING_GAME, active())
    }

    pub fn stop_the_running_game_in(lang: Lang) -> &'static str {
        pick(&TABLE_STOP_THE_RUNNING_GAME, lang)
    }

    static TABLE_STOP_THE_RUNNING_GAME: [&str; Lang::COUNT] = [
        "停止正在运行的游戏？",            // zh_cn
        "停止正在執行的遊戲？",            // zh_tw
        "実行中のゲームを停止しますか？",  // ja_jp
        "실행 중인 게임을 중지할까요?",    // ko_kr
        "Laufendes Spiel beenden?",        // de_de
        "Arrêter le jeu en cours ?",       // fr_fr
        "¿Detener el juego en ejecución?", // es_es
        "Parar o jogo em execução?",       // pt_br
        "Остановить запущенную игру?",     // ru_ru
        "Çalışan oyun durdurulsun mu?",    // tr_tr
        "Zatrzymać uruchomioną grę?",      // pl_pl
        "Stop the running game?",          // en_us
    ];

    pub fn this_may_corrupt_your_game_data_only_use_it_when_minecraft_is_stuck() -> &'static str {
        pick(
            &TABLE_THIS_MAY_CORRUPT_YOUR_GAME_DATA_ONLY_USE_IT_WHEN_MINECRAFT_IS_STUCK,
            active(),
        )
    }

    pub fn this_may_corrupt_your_game_data_only_use_it_when_minecraft_is_stuck_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_THIS_MAY_CORRUPT_YOUR_GAME_DATA_ONLY_USE_IT_WHEN_MINECRAFT_IS_STUCK,
            lang,
        )
    }

    static TABLE_THIS_MAY_CORRUPT_YOUR_GAME_DATA_ONLY_USE_IT_WHEN_MINECRAFT_IS_STUCK: [&str;
        Lang::COUNT] = [
        "这可能会导致你的游戏数据损坏，仅应在 Minecraft 异常卡死时使用。", // zh_cn
        "這可能會導致你的遊戲資料損壞，僅應在 Minecraft 異常卡死時使用。", // zh_tw
        "ゲームデータが破損する可能性があります。Minecraft が異常にフリーズした場合にのみ使用してください。", // ja_jp
        "게임 데이터가 손상될 수 있습니다. Minecraft가 비정상적으로 멈춘 경우에만 사용하세요.", // ko_kr
        "Dies kann deine Spieldaten beschädigen. Nur verwenden, wenn Minecraft nicht mehr reagiert.", // de_de
        "Cela peut corrompre les données de votre jeu. À utiliser uniquement si Minecraft est bloqué.", // fr_fr
        "Esto puede dañar los datos de tu juego. Úsalo solo cuando Minecraft se quede bloqueado.", // es_es
        "Isso pode corromper os dados do seu jogo. Use apenas quando o Minecraft travar.", // pt_br
        "Это может повредить данные игры. Используйте только если Minecraft завис.",       // ru_ru
        "Bu, oyun verilerinize zarar verebilir. Yalnızca Minecraft takıldığında kullanın.", // tr_tr
        "Może to uszkodzić dane gry. Używaj tylko wtedy, gdy Minecraft się zawiesi.",      // pl_pl
        "This may corrupt your game data. Only use it when Minecraft is stuck.",           // en_us
    ];
}

/// InstanceImport strings.
pub mod instance_import {
    use super::super::{Lang, active, pick};

    pub fn cancel() -> &'static str {
        pick(&TABLE_CANCEL, active())
    }

    pub fn cancel_in(lang: Lang) -> &'static str {
        pick(&TABLE_CANCEL, lang)
    }

    static TABLE_CANCEL: [&str; Lang::COUNT] = [
        "取消",       // zh_cn
        "取消",       // zh_tw
        "キャンセル", // ja_jp
        "취소",       // ko_kr
        "Abbrechen",  // de_de
        "Annuler",    // fr_fr
        "Cancelar",   // es_es
        "Cancelar",   // pt_br
        "Отмена",     // ru_ru
        "İptal",      // tr_tr
        "Anuluj",     // pl_pl
        "Cancel",     // en_us
    ];

    pub fn checking_files() -> &'static str {
        pick(&TABLE_CHECKING_FILES, active())
    }

    pub fn checking_files_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHECKING_FILES, lang)
    }

    static TABLE_CHECKING_FILES: [&str; Lang::COUNT] = [
        "正在检查文件",              // zh_cn
        "正在檢查檔案",              // zh_tw
        "ファイルを確認中",          // ja_jp
        "파일 확인 중",              // ko_kr
        "Dateien werden geprüft",    // de_de
        "Vérification des fichiers", // fr_fr
        "Comprobando archivos",      // es_es
        "Verificando arquivos",      // pt_br
        "Проверка файлов",           // ru_ru
        "Dosyalar kontrol ediliyor", // tr_tr
        "Sprawdzanie plików",        // pl_pl
        "Checking files",            // en_us
    ];

    pub fn could_not_check_the_modpack_files() -> &'static str {
        pick(&TABLE_COULD_NOT_CHECK_THE_MODPACK_FILES, active())
    }

    pub fn could_not_check_the_modpack_files_in(lang: Lang) -> &'static str {
        pick(&TABLE_COULD_NOT_CHECK_THE_MODPACK_FILES, lang)
    }

    static TABLE_COULD_NOT_CHECK_THE_MODPACK_FILES: [&str; Lang::COUNT] = [
        "无法检查整合包文件",                                // zh_cn
        "無法檢查整合包檔案",                                // zh_tw
        "MODパックのファイルを確認できませんでした",         // ja_jp
        "모드팩 파일을 확인할 수 없습니다",                  // ko_kr
        "Die Modpack-Dateien konnten nicht geprüft werden",  // de_de
        "Impossible de vérifier les fichiers du modpack",    // fr_fr
        "No se pudieron comprobar los archivos del modpack", // es_es
        "Não foi possível verificar os arquivos do modpack", // pt_br
        "Не удалось проверить файлы модпака",                // ru_ru
        "Mod paketi dosyaları kontrol edilemedi",            // tr_tr
        "Nie można sprawdzić plików modpacka",               // pl_pl
        "Could not check the modpack files",                 // en_us
    ];

    pub fn import() -> &'static str {
        pick(&TABLE_IMPORT, active())
    }

    pub fn import_in(lang: Lang) -> &'static str {
        pick(&TABLE_IMPORT, lang)
    }

    static TABLE_IMPORT: [&str; Lang::COUNT] = [
        "导入",          // zh_cn
        "匯入",          // zh_tw
        "インポート",    // ja_jp
        "가져오기",      // ko_kr
        "Importieren",   // de_de
        "Importer",      // fr_fr
        "Importar",      // es_es
        "Importar",      // pt_br
        "Импортировать", // ru_ru
        "İçe aktar",     // tr_tr
        "Importuj",      // pl_pl
        "Import",        // en_us
    ];

    pub fn import_anyway() -> &'static str {
        pick(&TABLE_IMPORT_ANYWAY, active())
    }

    pub fn import_anyway_in(lang: Lang) -> &'static str {
        pick(&TABLE_IMPORT_ANYWAY, lang)
    }

    static TABLE_IMPORT_ANYWAY: [&str; Lang::COUNT] = [
        "仍然导入",                // zh_cn
        "仍然匯入",                // zh_tw
        "それでもインポート",      // ja_jp
        "그래도 가져오기",         // ko_kr
        "Trotzdem importieren",    // de_de
        "Importer quand même",     // fr_fr
        "Importar de todos modos", // es_es
        "Importar mesmo assim",    // pt_br
        "Всё равно импортировать", // ru_ru
        "Yine de içe aktar",       // tr_tr
        "Zaimportuj mimo to",      // pl_pl
        "Import anyway",           // en_us
    ];

    pub fn import_this_instance() -> &'static str {
        pick(&TABLE_IMPORT_THIS_INSTANCE, active())
    }

    pub fn import_this_instance_in(lang: Lang) -> &'static str {
        pick(&TABLE_IMPORT_THIS_INSTANCE, lang)
    }

    static TABLE_IMPORT_THIS_INSTANCE: [&str; Lang::COUNT] = [
        "要导入这个实例吗？",                     // zh_cn
        "要匯入這個實例嗎？",                     // zh_tw
        "このインスタンスをインポートしますか？", // ja_jp
        "이 인스턴스를 가져올까요?",              // ko_kr
        "Diese Instanz importieren?",             // de_de
        "Importer cette instance ?",              // fr_fr
        "¿Importar esta instancia?",              // es_es
        "Importar esta instância?",               // pt_br
        "Импортировать этот экземпляр?",          // ru_ru
        "Bu örnek içe aktarılsın mı?",            // tr_tr
        "Zaimportować tę instancję?",             // pl_pl
        "Import this instance?",                  // en_us
    ];

    pub fn install() -> &'static str {
        pick(&TABLE_INSTALL, active())
    }

    pub fn install_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALL, lang)
    }

    static TABLE_INSTALL: [&str; Lang::COUNT] = [
        "安装",         // zh_cn
        "安裝",         // zh_tw
        "インストール", // ja_jp
        "설치",         // ko_kr
        "Installieren", // de_de
        "Installer",    // fr_fr
        "Instalar",     // es_es
        "Instalar",     // pt_br
        "Установить",   // ru_ru
        "Kur",          // tr_tr
        "Zainstaluj",   // pl_pl
        "Install",      // en_us
    ];

    pub fn install_anyway() -> &'static str {
        pick(&TABLE_INSTALL_ANYWAY, active())
    }

    pub fn install_anyway_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALL_ANYWAY, lang)
    }

    static TABLE_INSTALL_ANYWAY: [&str; Lang::COUNT] = [
        "仍然安装",                // zh_cn
        "仍然安裝",                // zh_tw
        "それでもインストール",    // ja_jp
        "그래도 설치",             // ko_kr
        "Trotzdem installieren",   // de_de
        "Installer quand même",    // fr_fr
        "Instalar de todos modos", // es_es
        "Instalar mesmo assim",    // pt_br
        "Всё равно установить",    // ru_ru
        "Yine de kur",             // tr_tr
        "Zainstaluj mimo to",      // pl_pl
        "Install anyway",          // en_us
    ];

    pub fn install_this_modpack() -> &'static str {
        pick(&TABLE_INSTALL_THIS_MODPACK, active())
    }

    pub fn install_this_modpack_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALL_THIS_MODPACK, lang)
    }

    static TABLE_INSTALL_THIS_MODPACK: [&str; Lang::COUNT] = [
        "要安装这个整合包吗？",                  // zh_cn
        "要安裝這個整合包嗎？",                  // zh_tw
        "このMODパックをインストールしますか？", // ja_jp
        "이 모드팩을 설치할까요?",               // ko_kr
        "Dieses Modpack installieren?",          // de_de
        "Installer ce modpack ?",                // fr_fr
        "¿Instalar este modpack?",               // es_es
        "Instalar este modpack?",                // pt_br
        "Установить этот модпак?",               // ru_ru
        "Bu mod paketi kurulsun mu?",            // tr_tr
        "Zainstalować ten modpack?",             // pl_pl
        "Install this modpack?",                 // en_us
    ];

    pub fn instance_name() -> &'static str {
        pick(&TABLE_INSTANCE_NAME, active())
    }

    pub fn instance_name_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTANCE_NAME, lang)
    }

    static TABLE_INSTANCE_NAME: [&str; Lang::COUNT] = [
        "实例名称",               // zh_cn
        "實例名稱",               // zh_tw
        "インスタンス名",         // ja_jp
        "인스턴스 이름",          // ko_kr
        "Instanzname",            // de_de
        "Nom de l'instance",      // fr_fr
        "Nombre de la instancia", // es_es
        "Nome da instância",      // pt_br
        "Имя экземпляра",         // ru_ru
        "Örnek adı",              // tr_tr
        "Nazwa instancji",        // pl_pl
        "Instance name",          // en_us
    ];

    pub fn retry() -> &'static str {
        pick(&TABLE_RETRY, active())
    }

    pub fn retry_in(lang: Lang) -> &'static str {
        pick(&TABLE_RETRY, lang)
    }

    static TABLE_RETRY: [&str; Lang::COUNT] = [
        "重试",             // zh_cn
        "重試",             // zh_tw
        "再試行",           // ja_jp
        "다시 시도",        // ko_kr
        "Erneut versuchen", // de_de
        "Réessayer",        // fr_fr
        "Reintentar",       // es_es
        "Tentar novamente", // pt_br
        "Повторить",        // ru_ru
        "Yeniden dene",     // tr_tr
        "Spróbuj ponownie", // pl_pl
        "Retry",            // en_us
    ];

    pub fn some_modpack_files_cannot_be_downloaded_automatically() -> &'static str {
        pick(
            &TABLE_SOME_MODPACK_FILES_CANNOT_BE_DOWNLOADED_AUTOMATICALLY,
            active(),
        )
    }

    pub fn some_modpack_files_cannot_be_downloaded_automatically_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_SOME_MODPACK_FILES_CANNOT_BE_DOWNLOADED_AUTOMATICALLY,
            lang,
        )
    }

    static TABLE_SOME_MODPACK_FILES_CANNOT_BE_DOWNLOADED_AUTOMATICALLY: [&str; Lang::COUNT] = [
        "部分整合包文件无法自动下载",                          // zh_cn
        "部分整合包檔案無法自動下載",                          // zh_tw
        "一部のMODパックファイルを自動ダウンロードできません", // ja_jp
        "일부 모드팩 파일을 자동으로 다운로드할 수 없습니다",  // ko_kr
        "Einige Modpack-Dateien können nicht automatisch heruntergeladen werden", // de_de
        "Certains fichiers du modpack ne peuvent pas être téléchargés automatiquement", // fr_fr
        "Algunos archivos del modpack no se pueden descargar automáticamente", // es_es
        "Alguns arquivos do modpack não podem ser baixados automaticamente", // pt_br
        "Некоторые файлы модпака не удаётся скачать автоматически", // ru_ru
        "Bazı mod paketi dosyaları otomatik olarak indirilemiyor", // tr_tr
        "Niektórych plików modpacka nie można pobrać automatycznie", // pl_pl
        "Some modpack files cannot be downloaded automatically", // en_us
    ];

    pub fn the_modpack_s_file_list_could_not_be_fetched_check_your_connection_then_retry()
    -> &'static str {
        pick(
            &TABLE_THE_MODPACK_S_FILE_LIST_COULD_NOT_BE_FETCHED_CHECK_YOUR_CONNECTION_THEN_RETRY,
            active(),
        )
    }

    pub fn the_modpack_s_file_list_could_not_be_fetched_check_your_connection_then_retry_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_THE_MODPACK_S_FILE_LIST_COULD_NOT_BE_FETCHED_CHECK_YOUR_CONNECTION_THEN_RETRY,
            lang,
        )
    }

    static TABLE_THE_MODPACK_S_FILE_LIST_COULD_NOT_BE_FETCHED_CHECK_YOUR_CONNECTION_THEN_RETRY:
        [&str; Lang::COUNT] = [
        "无法获取整合包的文件列表。请检查网络连接后重试。", // zh_cn
        "無法取得整合包的檔案清單。請檢查網路連線後重試。", // zh_tw
        "MODパックのファイル一覧を取得できませんでした。接続を確認してから再試行してください。", // ja_jp
        "모드팩 파일 목록을 가져올 수 없습니다. 연결을 확인한 후 다시 시도하세요.", // ko_kr
        "Die Dateiliste des Modpacks konnte nicht geladen werden. Prüfe deine Verbindung und versuche es erneut.", // de_de
        "La liste des fichiers du modpack n'a pas pu être récupérée. Vérifiez votre connexion, puis réessayez.", // fr_fr
        "No se pudo obtener la lista de archivos del modpack. Comprueba tu conexión y vuelve a intentarlo.", // es_es
        "Não foi possível obter a lista de arquivos do modpack. Verifique sua conexão e tente novamente.", // pt_br
        "Не удалось получить список файлов модпака. Проверьте соединение и повторите попытку.", // ru_ru
        "Mod paketinin dosya listesi alınamadı. Bağlantınızı kontrol edip yeniden deneyin.", // tr_tr
        "Nie udało się pobrać listy plików modpacka. Sprawdź połączenie i spróbuj ponownie.", // pl_pl
        "The modpack's file list could not be fetched. Check your connection, then retry.", // en_us
    ];

    pub fn the_pack_lists_files_the_launcher_could_not_resolve_continue_without_them_or_cancel_and_download_them_manually()
    -> &'static str {
        pick(&TABLE_THE_PACK_LISTS_FILES_THE_LAUNCHER_COULD_NOT_RESOLVE_CONTINUE_WITHOUT_THEM_OR_CANCEL_AND_DOWNLOAD_THEM_MANUALLY, active())
    }

    pub fn the_pack_lists_files_the_launcher_could_not_resolve_continue_without_them_or_cancel_and_download_them_manually_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_THE_PACK_LISTS_FILES_THE_LAUNCHER_COULD_NOT_RESOLVE_CONTINUE_WITHOUT_THEM_OR_CANCEL_AND_DOWNLOAD_THEM_MANUALLY, lang)
    }

    static TABLE_THE_PACK_LISTS_FILES_THE_LAUNCHER_COULD_NOT_RESOLVE_CONTINUE_WITHOUT_THEM_OR_CANCEL_AND_DOWNLOAD_THEM_MANUALLY: [&str; Lang::COUNT] = [
        "整合包列出了启动器无法解析的文件。你可以不带这些文件继续，或取消后手动下载。", // zh_cn
        "整合包列出了啟動器無法解析的檔案。你可以不帶這些檔案繼續，或取消後手動下載。", // zh_tw
        "MODパックに、ランチャーが解決できないファイルが含まれています。これらを含めずに続行するか、キャンセルして手動でダウンロードしてください。", // ja_jp
        "모드팩에 런처가 확인할 수 없는 파일이 있습니다. 이 파일 없이 계속하거나 취소하고 직접 다운로드하세요.", // ko_kr
        "Das Modpack nennt Dateien, die der Launcher nicht auflösen konnte. Fahre ohne sie fort oder brich ab und lade sie manuell herunter.", // de_de
        "Le modpack répertorie des fichiers que le lanceur n'a pas pu résoudre. Continuez sans eux ou annulez et téléchargez-les manuellement.", // fr_fr
        "El modpack incluye archivos que el launcher no pudo resolver. Continúa sin ellos o cancela y descárgalos manualmente.", // es_es
        "O modpack lista arquivos que o launcher não conseguiu resolver. Continue sem eles ou cancele e baixe-os manualmente.", // pt_br
        "Модпак содержит файлы, которые лаунчер не смог определить. Продолжите без них или отмените и скачайте их вручную.", // ru_ru
        "Mod paketi, başlatıcının çözümleyemediği dosyalar içeriyor. Bunlar olmadan devam edin veya iptal edip elle indirin.", // tr_tr
        "Modpack zawiera pliki, których launcher nie mógł rozpoznać. Kontynuuj bez nich lub anuluj i pobierz je ręcznie.", // pl_pl
        "The pack lists files the launcher could not resolve. Continue without them, or cancel and download them manually.", // en_us
    ];
}

/// LicensesDialog strings.
pub mod licenses_dialog {
    use super::super::{Lang, active, pick};

    pub fn license_not_declared() -> &'static str {
        pick(&TABLE_LICENSE_NOT_DECLARED, active())
    }

    pub fn license_not_declared_in(lang: Lang) -> &'static str {
        pick(&TABLE_LICENSE_NOT_DECLARED, lang)
    }

    static TABLE_LICENSE_NOT_DECLARED: [&str; Lang::COUNT] = [
        "未声明许可证",               // zh_cn
        "未宣告授權條款",             // zh_tw
        "ライセンスが未記載",         // ja_jp
        "라이선스 미표기",            // ko_kr
        "Lizenz nicht angegeben",     // de_de
        "Licence non déclarée",       // fr_fr
        "Licencia no declarada",      // es_es
        "Licença não declarada",      // pt_br
        "Лицензия не указана",        // ru_ru
        "Lisans belirtilmemiş",       // tr_tr
        "Nie zadeklarowano licencji", // pl_pl
        "License not declared",       // en_us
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

/// ModInstall strings.
pub mod mod_install {
    use super::super::{Lang, active, pick};

    pub fn cancel() -> &'static str {
        pick(&TABLE_CANCEL, active())
    }

    pub fn cancel_in(lang: Lang) -> &'static str {
        pick(&TABLE_CANCEL, lang)
    }

    static TABLE_CANCEL: [&str; Lang::COUNT] = [
        "取消",       // zh_cn
        "取消",       // zh_tw
        "キャンセル", // ja_jp
        "취소",       // ko_kr
        "Abbrechen",  // de_de
        "Annuler",    // fr_fr
        "Cancelar",   // es_es
        "Cancelar",   // pt_br
        "Отмена",     // ru_ru
        "İptal",      // tr_tr
        "Anuluj",     // pl_pl
        "Cancel",     // en_us
    ];

    pub fn install() -> &'static str {
        pick(&TABLE_INSTALL, active())
    }

    pub fn install_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALL, lang)
    }

    static TABLE_INSTALL: [&str; Lang::COUNT] = [
        "安装",         // zh_cn
        "安裝",         // zh_tw
        "インストール", // ja_jp
        "설치",         // ko_kr
        "Installieren", // de_de
        "Installer",    // fr_fr
        "Instalar",     // es_es
        "Instalar",     // pt_br
        "Установить",   // ru_ru
        "Kur",          // tr_tr
        "Zainstaluj",   // pl_pl
        "Install",      // en_us
    ];

    pub fn install_these_mods() -> &'static str {
        pick(&TABLE_INSTALL_THESE_MODS, active())
    }

    pub fn install_these_mods_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALL_THESE_MODS, lang)
    }

    static TABLE_INSTALL_THESE_MODS: [&str; Lang::COUNT] = [
        "要安装这些 Mod 吗？",                 // zh_cn
        "要安裝這些 Mod 嗎？",                 // zh_tw
        "これらのMODをインストールしますか？", // ja_jp
        "이 모드들을 설치할까요?",             // ko_kr
        "Diese Mods installieren?",            // de_de
        "Installer ces mods ?",                // fr_fr
        "¿Instalar estos mods?",               // es_es
        "Instalar estes mods?",                // pt_br
        "Установить эти моды?",                // ru_ru
        "Bu modlar kurulsun mu?",              // tr_tr
        "Zainstalować te mody?",               // pl_pl
        "Install these mods?",                 // en_us
    ];

    pub fn install_this_mod() -> &'static str {
        pick(&TABLE_INSTALL_THIS_MOD, active())
    }

    pub fn install_this_mod_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALL_THIS_MOD, lang)
    }

    static TABLE_INSTALL_THIS_MOD: [&str; Lang::COUNT] = [
        "要安装这个 Mod 吗？",             // zh_cn
        "要安裝這個 Mod 嗎？",             // zh_tw
        "このMODをインストールしますか？", // ja_jp
        "이 모드를 설치할까요?",           // ko_kr
        "Diesen Mod installieren?",        // de_de
        "Installer ce mod ?",              // fr_fr
        "¿Instalar este mod?",             // es_es
        "Instalar este mod?",              // pt_br
        "Установить этот мод?",            // ru_ru
        "Bu mod kurulsun mu?",             // tr_tr
        "Zainstalować ten mod?",           // pl_pl
        "Install this mod?",               // en_us
    ];

    pub fn instance() -> &'static str {
        pick(&TABLE_INSTANCE, active())
    }

    pub fn instance_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTANCE, lang)
    }

    static TABLE_INSTANCE: [&str; Lang::COUNT] = [
        "实例",         // zh_cn
        "實例",         // zh_tw
        "インスタンス", // ja_jp
        "인스턴스",     // ko_kr
        "Instanz",      // de_de
        "Instance",     // fr_fr
        "Instancia",    // es_es
        "Instância",    // pt_br
        "Экземпляр",    // ru_ru
        "Örnek",        // tr_tr
        "Instancja",    // pl_pl
        "Instance",     // en_us
    ];

    pub fn the_files_are_copied_into_this_instance_s_mods_folder() -> &'static str {
        pick(
            &TABLE_THE_FILES_ARE_COPIED_INTO_THIS_INSTANCE_S_MODS_FOLDER,
            active(),
        )
    }

    pub fn the_files_are_copied_into_this_instance_s_mods_folder_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_THE_FILES_ARE_COPIED_INTO_THIS_INSTANCE_S_MODS_FOLDER,
            lang,
        )
    }

    static TABLE_THE_FILES_ARE_COPIED_INTO_THIS_INSTANCE_S_MODS_FOLDER: [&str; Lang::COUNT] = [
        "文件将被复制到该实例的 mods 文件夹。", // zh_cn
        "檔案將被複製到該實例的 mods 資料夾。", // zh_tw
        "ファイルはこのインスタンスの mods フォルダーにコピーされます。", // ja_jp
        "파일이 이 인스턴스의 mods 폴더로 복사됩니다.", // ko_kr
        "Die Dateien werden in den mods-Ordner dieser Instanz kopiert.", // de_de
        "Les fichiers sont copiés dans le dossier mods de cette instance.", // fr_fr
        "Los archivos se copian en la carpeta mods de esta instancia.", // es_es
        "Os arquivos são copiados para a pasta mods desta instância.", // pt_br
        "Файлы будут скопированы в папку mods этого экземпляра.", // ru_ru
        "Dosyalar bu örneğin mods klasörüne kopyalanır.", // tr_tr
        "Pliki zostaną skopiowane do folderu mods tej instancji.", // pl_pl
        "The files are copied into this instance's mods folder.", // en_us
    ];
}

/// RestartRequired strings.
pub mod restart_required {
    use super::super::{Lang, active, pick};

    pub fn later() -> &'static str {
        pick(&TABLE_LATER, active())
    }

    pub fn later_in(lang: Lang) -> &'static str {
        pick(&TABLE_LATER, lang)
    }

    static TABLE_LATER: [&str; Lang::COUNT] = [
        "稍后",       // zh_cn
        "稍後",       // zh_tw
        "後で",       // ja_jp
        "나중에",     // ko_kr
        "Später",     // de_de
        "Plus tard",  // fr_fr
        "Más tarde",  // es_es
        "Mais tarde", // pt_br
        "Позже",      // ru_ru
        "Daha sonra", // tr_tr
        "Później",    // pl_pl
        "Later",      // en_us
    ];

    pub fn restart_now() -> &'static str {
        pick(&TABLE_RESTART_NOW, active())
    }

    pub fn restart_now_in(lang: Lang) -> &'static str {
        pick(&TABLE_RESTART_NOW, lang)
    }

    static TABLE_RESTART_NOW: [&str; Lang::COUNT] = [
        "立即重启",               // zh_cn
        "立即重新啟動",           // zh_tw
        "今すぐ再起動",           // ja_jp
        "지금 재시작",            // ko_kr
        "Jetzt neu starten",      // de_de
        "Redémarrer maintenant",  // fr_fr
        "Reiniciar ahora",        // es_es
        "Reiniciar agora",        // pt_br
        "Перезапустить сейчас",   // ru_ru
        "Şimdi yeniden başlat",   // tr_tr
        "Uruchom ponownie teraz", // pl_pl
        "Restart now",            // en_us
    ];

    pub fn restart_required() -> &'static str {
        pick(&TABLE_RESTART_REQUIRED, active())
    }

    pub fn restart_required_in(lang: Lang) -> &'static str {
        pick(&TABLE_RESTART_REQUIRED, lang)
    }

    static TABLE_RESTART_REQUIRED: [&str; Lang::COUNT] = [
        "需要重启",                      // zh_cn
        "需要重新啟動",                  // zh_tw
        "再起動が必要です",              // ja_jp
        "재시작 필요",                   // ko_kr
        "Neustart erforderlich",         // de_de
        "Redémarrage requis",            // fr_fr
        "Reinicio necesario",            // es_es
        "Reinicialização necessária",    // pt_br
        "Требуется перезапуск",          // ru_ru
        "Yeniden başlatma gerekli",      // tr_tr
        "Wymagane ponowne uruchomienie", // pl_pl
        "Restart required",              // en_us
    ];

    pub fn the_launcher_must_restart_before_the_new_storage_location_is_used() -> &'static str {
        pick(
            &TABLE_THE_LAUNCHER_MUST_RESTART_BEFORE_THE_NEW_STORAGE_LOCATION_IS_USED,
            active(),
        )
    }

    pub fn the_launcher_must_restart_before_the_new_storage_location_is_used_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_THE_LAUNCHER_MUST_RESTART_BEFORE_THE_NEW_STORAGE_LOCATION_IS_USED,
            lang,
        )
    }

    static TABLE_THE_LAUNCHER_MUST_RESTART_BEFORE_THE_NEW_STORAGE_LOCATION_IS_USED: [&str;
        Lang::COUNT] = [
        "必须重启启动器才能使用新的存储位置。",     // zh_cn
        "必須重新啟動啟動器才能使用新的儲存位置。", // zh_tw
        "新しい保存先を使用するには、ランチャーを再起動する必要があります。", // ja_jp
        "새 저장 위치를 사용하려면 런처를 다시 시작해야 합니다.", // ko_kr
        "Der Launcher muss neu gestartet werden, bevor der neue Speicherort verwendet wird.", // de_de
        "Le launcher doit redémarrer avant que le nouvel emplacement de stockage soit utilisé.", // fr_fr
        "El launcher debe reiniciarse antes de usar la nueva ubicación de almacenamiento.", // es_es
        "O launcher precisa ser reiniciado antes que o novo local de armazenamento seja usado.", // pt_br
        "Лаунчер необходимо перезапустить, чтобы использовать новое расположение.", // ru_ru
        "Yeni depolama konumunun kullanılması için başlatıcının yeniden başlatılması gerekir.", // tr_tr
        "Launcher musi zostać ponownie uruchomiony, zanim nowa lokalizacja magazynu zostanie użyta.", // pl_pl
        "The launcher must restart before the new storage location is used.", // en_us
    ];
}
