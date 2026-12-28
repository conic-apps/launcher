// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The music player

/// MusicPlayerOverlay strings.
pub mod music_player_overlay {
    use super::super::{Lang, active, pick};

    pub fn next() -> &'static str {
        pick(&TABLE_NEXT, active())
    }

    pub fn next_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEXT, lang)
    }

    static TABLE_NEXT: [&str; Lang::COUNT] = [
        "下一曲",    // zh_cn
        "下一曲",    // zh_tw
        "次へ",      // ja_jp
        "다음 곡",   // ko_kr
        "Nächster",  // de_de
        "Suivant",   // fr_fr
        "Siguiente", // es_es
        "Próxima",   // pt_br
        "Следующий", // ru_ru
        "Sonraki",   // tr_tr
        "Następny",  // pl_pl
        "Next",      // en_us
    ];

    pub fn no_music() -> &'static str {
        pick(&TABLE_NO_MUSIC, active())
    }

    pub fn no_music_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_MUSIC, lang)
    }

    static TABLE_NO_MUSIC: [&str; Lang::COUNT] = [
        "暂无音乐",         // zh_cn
        "暫無音樂",         // zh_tw
        "音楽がありません", // ja_jp
        "음악 없음",        // ko_kr
        "Keine Musik",      // de_de
        "Aucune musique",   // fr_fr
        "Sin música",       // es_es
        "Nenhuma música",   // pt_br
        "Нет музыки",       // ru_ru
        "Müzik yok",        // tr_tr
        "Brak muzyki",      // pl_pl
        "No music",         // en_us
    ];

    pub fn empty_playlist() -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST, active())
    }

    pub fn empty_playlist_in(lang: Lang) -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST, lang)
    }

    static TABLE_EMPTY_PLAYLIST: [&str; Lang::COUNT] = [
        "播放列表为空",                        // zh_cn
        "播放清單為空",                        // zh_tw
        "プレイリストは空です",                // ja_jp
        "재생 목록이 비어 있습니다",           // ko_kr
        "Wiedergabeliste ist leer",            // de_de
        "La liste de lecture est vide",        // fr_fr
        "La lista de reproducción está vacía", // es_es
        "A playlist está vazia",               // pt_br
        "Плейлист пуст",                       // ru_ru
        "Çalma listesi boş",                   // tr_tr
        "Lista odtwarzania jest pusta",        // pl_pl
        "Playlist is empty",                   // en_us
    ];

    pub fn empty_playlist_hint() -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST_HINT, active())
    }

    pub fn empty_playlist_hint_in(lang: Lang) -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST_HINT, lang)
    }

    static TABLE_EMPTY_PLAYLIST_HINT: [&str; Lang::COUNT] = [
        "将音频文件放入",                      // zh_cn
        "將音訊檔案放入",                      // zh_tw
        "",                                    // ja_jp
        "",                                    // ko_kr
        "Füge Audiodateien zum ",              // de_de
        "Ajoutez des fichiers audio dans le ", // fr_fr
        "Agrega archivos de audio a la ",      // es_es
        "Adicione arquivos de áudio à ",       // pt_br
        "Добавьте аудиофайлы в ",              // ru_ru
        "Çalmak için ",                        // tr_tr
        "Dodaj pliki audio do ",               // pl_pl
        "Add audio files to the ",             // en_us
    ];

    pub fn empty_playlist_hint_link() -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST_HINT_LINK, active())
    }

    pub fn empty_playlist_hint_link_in(lang: Lang) -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST_HINT_LINK, lang)
    }

    static TABLE_EMPTY_PLAYLIST_HINT_LINK: [&str; Lang::COUNT] = [
        "音乐文件夹",         // zh_cn
        "音樂資料夾",         // zh_tw
        "音楽フォルダ",       // ja_jp
        "음악 폴더",          // ko_kr
        "Musikordner",        // de_de
        "dossier de musique", // fr_fr
        "carpeta de música",  // es_es
        "pasta de músicas",   // pt_br
        "папку с музыкой",    // ru_ru
        "müzik klasörüne",    // tr_tr
        "folderu z muzyką",   // pl_pl
        "music folder",       // en_us
    ];

    pub fn empty_playlist_hint_end() -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST_HINT_END, active())
    }

    pub fn empty_playlist_hint_end_in(lang: Lang) -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST_HINT_END, lang)
    }

    static TABLE_EMPTY_PLAYLIST_HINT_END: [&str; Lang::COUNT] = [
        "即可开始播放",                           // zh_cn
        "即可開始播放",                           // zh_tw
        "にオーディオファイルを追加してください", // ja_jp
        "에 오디오 파일을 추가하세요",            // ko_kr
        " hinzu, um sie abzuspielen",             // de_de
        "",                                       // fr_fr
        "",                                       // es_es
        "",                                       // pt_br
        "",                                       // ru_ru
        " ses dosyaları ekleyin",                 // tr_tr
        "",                                       // pl_pl
        " to get started",                        // en_us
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

    pub fn pause() -> &'static str {
        pick(&TABLE_PAUSE, active())
    }

    pub fn pause_in(lang: Lang) -> &'static str {
        pick(&TABLE_PAUSE, lang)
    }

    static TABLE_PAUSE: [&str; Lang::COUNT] = [
        "暂停",      // zh_cn
        "暫停",      // zh_tw
        "一時停止",  // ja_jp
        "일시정지",  // ko_kr
        "Pause",     // de_de
        "Pause",     // fr_fr
        "Pausar",    // es_es
        "Pausar",    // pt_br
        "Пауза",     // ru_ru
        "Duraklat",  // tr_tr
        "Wstrzymaj", // pl_pl
        "Pause",     // en_us
    ];

    pub fn play() -> &'static str {
        pick(&TABLE_PLAY, active())
    }

    pub fn play_in(lang: Lang) -> &'static str {
        pick(&TABLE_PLAY, lang)
    }

    static TABLE_PLAY: [&str; Lang::COUNT] = [
        "播放",          // zh_cn
        "播放",          // zh_tw
        "再生",          // ja_jp
        "재생",          // ko_kr
        "Abspielen",     // de_de
        "Lecture",       // fr_fr
        "Reproducir",    // es_es
        "Reproduzir",    // pt_br
        "Воспроизвести", // ru_ru
        "Oynat",         // tr_tr
        "Odtwórz",       // pl_pl
        "Play",          // en_us
    ];

    pub fn playlist() -> &'static str {
        pick(&TABLE_PLAYLIST, active())
    }

    pub fn playlist_in(lang: Lang) -> &'static str {
        pick(&TABLE_PLAYLIST, lang)
    }

    static TABLE_PLAYLIST: [&str; Lang::COUNT] = [
        "播放列表",              // zh_cn
        "播放清單",              // zh_tw
        "プレイリスト",          // ja_jp
        "재생 목록",             // ko_kr
        "Wiedergabeliste",       // de_de
        "Liste de lecture",      // fr_fr
        "Lista de reproducción", // es_es
        "Playlist",              // pt_br
        "Плейлист",              // ru_ru
        "Çalma listesi",         // tr_tr
        "Lista odtwarzania",     // pl_pl
        "Playlist",              // en_us
    ];

    pub fn previous() -> &'static str {
        pick(&TABLE_PREVIOUS, active())
    }

    pub fn previous_in(lang: Lang) -> &'static str {
        pick(&TABLE_PREVIOUS, lang)
    }

    static TABLE_PREVIOUS: [&str; Lang::COUNT] = [
        "上一曲",     // zh_cn
        "上一曲",     // zh_tw
        "前へ",       // ja_jp
        "이전 곡",    // ko_kr
        "Vorheriger", // de_de
        "Précédent",  // fr_fr
        "Anterior",   // es_es
        "Anterior",   // pt_br
        "Предыдущий", // ru_ru
        "Önceki",     // tr_tr
        "Poprzedni",  // pl_pl
        "Previous",   // en_us
    ];

    pub fn repeat() -> &'static str {
        pick(&TABLE_REPEAT, active())
    }

    pub fn repeat_in(lang: Lang) -> &'static str {
        pick(&TABLE_REPEAT, lang)
    }

    static TABLE_REPEAT: [&str; Lang::COUNT] = [
        "循环播放",    // zh_cn
        "重複播放",    // zh_tw
        "リピート",    // ja_jp
        "반복",        // ko_kr
        "Wiederholen", // de_de
        "Répéter",     // fr_fr
        "Repetir",     // es_es
        "Repetir",     // pt_br
        "Повтор",      // ru_ru
        "Tekrarla",    // tr_tr
        "Powtarzaj",   // pl_pl
        "Repeat",      // en_us
    ];

    pub fn shuffle() -> &'static str {
        pick(&TABLE_SHUFFLE, active())
    }

    pub fn shuffle_in(lang: Lang) -> &'static str {
        pick(&TABLE_SHUFFLE, lang)
    }

    static TABLE_SHUFFLE: [&str; Lang::COUNT] = [
        "随机播放",             // zh_cn
        "隨機播放",             // zh_tw
        "シャッフル",           // ja_jp
        "셔플",                 // ko_kr
        "Zufällige Wiedergabe", // de_de
        "Lecture aléatoire",    // fr_fr
        "Aleatorio",            // es_es
        "Aleatório",            // pt_br
        "Перемешать",           // ru_ru
        "Karıştır",             // tr_tr
        "Losowo",               // pl_pl
        "Shuffle",              // en_us
    ];
}
