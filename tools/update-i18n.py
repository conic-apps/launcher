#!/usr/bin/env python3
# Conic Launcher
# Copyright 2022-2026 ConicMC developers. All rights reserved.
# SPDX-License-Identifier: GPL-3.0-only

"""Add, re-key and drop entries in the app's `.po` catalogues.

The catalogues were seeded by hand, and a few of the entries drifted away from
the `.slint` files they belong to — a component that was renamed left its
sentences under the old name, and a string that was added to a component nobody
re-extracted never made it in at all. At runtime a drifted entry is invisible:
`@tr` resolves under the *component's* name, so the lookup misses and the
sentence falls back to its English source, in every language.

So this takes the truth from three places and writes the catalogues back:

  * `slint-tr-extractor`'s `.pot`, for which `(context, msgid)` pairs the `.slint`
    files actually contain — until `ui/` is gone, which is when the iced
    frontend's own call sites below take the job over;
  * the iced frontend's `t("Context", "Sentence")` and `t_args(…)` calls under
    `app/src/iced/`, which are the ported `.slint` strings and carry the same
    context (`@tr("SetupView" => "…")` becomes `t("SetupView", "…")`);
  * a table here, for what each of those pairs says in each of the twelve
    languages.

A pair that is in the `.pot` and has no translation below is reported and left
alone, rather than being written as an identity — a visible gap in the catalogue
is better than a sentence nobody will notice is missing. A pair the iced frontend
asks for that no catalogue ends up with is reported too: at runtime it reads as
English in all twelve, with nothing logged.

    (the `.slint` tree is gone; the iced call sites are what is left)
    python3 tools/update-i18n.py messages.pot

The `.pot` is optional. Without it the wanted pairs are the iced call sites'
alone, which is what the tree needs once no `.slint` file is left, and it is how
the script runs today without `slint-tr-extractor` installed.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

APP = Path(__file__).resolve().parent.parent
I18N = APP / "i18n"
DOMAIN = "conic-ui"
# The iced frontend's modules, where the ported `.slint` strings are asked for.
ICED = APP / "app" / "src" / "iced"

# The languages, in the order the settings pickers list them.
LANGUAGES = [
    "zh_CN",
    "zh_TW",
    "ja_JP",
    "ko_KR",
    "de_DE",
    "fr_FR",
    "es_ES",
    "pt_BR",
    "ru_RU",
    "tr_TR",
    "pl_PL",
    "en_US",
]

# ---------------------------------------------------------------------------
# Re-keys: (old context, old msgid) -> new context. The sentences and their
# translations are already right; only the component they are looked up under
# moved.
# ---------------------------------------------------------------------------

# `ContentModsCurseforge`/`ContentModsModrinth`/… were folded into one
# `ContentCardGrid` with a `panels.slint` per panel, so the empty state each
# remote list draws now resolves under its own panel's name.
# The import dialog now takes another launcher's instances as well as packs, so
# its sentences are looked up under `InstanceImport` rather than `ModpackImport`.
# The setup wizard's palette step is the theme step, and the appearance settings'
# palette group is the theme group.
# The account view overlay is the account details overlay, split into one file per
# section; its `@tr` contexts name the overlay, not the file.
CONTEXT_RENAME = {
    "ModpackImport": "InstanceImport",
    "SetupPalette": "SetupTheme",
    "AccountView": "AccountDetails",
}

RECONTEXT = {
    ("RemoteListView", "Try adjusting keywords or filters and search again"): [
        "ContentModsPanel",
        "ContentResourcepacksPanel",
        "ContentPacksPanel",
    ],
    # The music player's strings were catalogued without a context, which means
    # they were only ever reachable by a component that did not exist.
    (None, "Shuffle"): ["MusicPlayerOverlay"],
    (None, "Repeat"): ["MusicPlayerOverlay"],
    (None, "Previous"): ["MusicPlayerOverlay"],
    (None, "Play"): ["MusicPlayerOverlay"],
    (None, "Pause"): ["MusicPlayerOverlay"],
    (None, "Next"): ["MusicPlayerOverlay"],
    (None, "Open music folder"): ["MusicPlayerOverlay"],
    (None, "Playlist"): ["MusicPlayerOverlay"],
    (None, "Nothing here"): ["MusicPlayerOverlay"],
    # The install progress moved from the launch screen to the strip beside the
    # game view's launch button, so its sentences resolve under
    # `GameInstallText` now. "Verifying game files", "Downloading game files {} /
    # {}" and "Preparing" stay under `LaunchView`: the launch screen's own file
    # check uses the same wording, so one entry still serves both surfaces.
    ("LaunchView", "Preparing download"): ["GameInstallText"],
    ("LaunchView", "Checking Java runtime"): ["GameInstallText"],
    ("LaunchView", "Downloading Java {}/{}"): ["GameInstallText"],
    ("LaunchView", "Installing {}"): ["GameInstallText"],
    ("LaunchView", "Downloading {} installer"): ["GameInstallText"],
    ("LaunchView", "Downloading dependencies"): ["GameInstallText"],
    ("LaunchView", "Running {} installer: {}"): ["GameInstallText"],
    # Settings dropped its narrow page and the nav/body pair that the page and
    # the drawer used to share. The drawer now owns both lists itself, so these
    # labels resolve under `SettingsOverlay` instead of `SettingsView`.
    ("SettingsView", "General"): ["SettingsOverlay"],
    ("SettingsView", "Launch"): ["SettingsOverlay"],
    ("SettingsView", "Java"): ["SettingsOverlay"],
    ("SettingsView", "Appearance"): ["SettingsOverlay"],
    ("SettingsView", "Audio"): ["SettingsOverlay"],
    ("SettingsView", "Download"): ["SettingsOverlay"],
    ("SettingsView", "Accessibility"): ["SettingsOverlay"],
    ("SettingsView", "About"): ["SettingsOverlay"],
    # `instances-list.slint`'s rows were split into `InstanceGroupRow` and
    # `InstanceListCard`, so their sentences now resolve under the new
    # components rather than the whole list.
    ("InstancesList", "Favorites"): ["InstanceGroupRow"],
    ("InstancesList", "All instances"): ["InstanceGroupRow"],
    ("InstancesList", "Last played: "): ["InstanceListCard"],
    # The footer's account pill moved to the title bar, so its logged-out sentence
    # is looked up under the chip that draws it now.
    ("GameFooterBar", "Not logged in"): ["TitleBarAccountButton"],
    # The content browser's empty and failure placeholder were catalogued under
    # `ContentNotFound`, a component that no longer exists: the placeholder is
    # `EmptyState` in `graphics/display/empty-state.slint` now, so every `@tr`
    # there missed and fell back to English.
    ("ContentNotFound", "No results match the current filter"): ["EmptyState"],
    ("ContentNotFound", "Search failed, please try again"): ["EmptyState"],
    ("ContentNotFound", "Click here to retry"): ["EmptyState"],
    # The summary's content rows became the footer's entry tiles; the three
    # labels moved with their entry points.
    ("InstanceSummary", "Saves"): ["GameFooterBar"],
    ("InstanceSummary", "Mods"): ["GameFooterBar"],
    ("InstanceSummary", "Resource packs"): ["GameFooterBar"],
}

# Sentences to drop: a component that no longer exists at all.
DROP = {
    ("RemoteListView", "Try adjusting keywords or filters and search again"),
    # The screenshot viewer lost its only entry point with the summary's content
    # rows, so its panel and its strings are gone.
    ("InstanceSummary", "Screenshots"),
    ("ContentScreenshotsPanel", "Loading..."),
    ("ContentScreenshotsPanel", "No screenshots"),
    # The content detail panel's action pill owns its labels now, so these two
    # move to `DetailPill`'s context.
    ("DetailBody", "Download"),
    ("DetailBody", "Remove"),
    # The appearance settings' group is titled "Theme" now, which re-keys the
    # entry; `SAVE_TAGS` carries the translations across.
    ("SettingsAppearance", "Palette"),
    # The Data storage rows used to carry a "Change" button; the row itself is
    # the chooser now.
    ("SettingsGeneral", "Change"),
    # The Data storage rows' "Instances" label was clarified to say it holds the
    # game data too.
    ("SettingsGeneral", "Instances"),
    ("SetupStorage", "Instances"),
    # The title bar's search field used to be a sentence with an ellipsis.
    ("App", "Search or type a command…"),
    # The add-account dialog's title shortened from a sentence to "Sign in".
    ("AccountAdd", "Choose an auth service and add an account"),
    # The browser flow's copy-link instruction was reworded: the paragraph now
    # tells the reader to click the link box below instead of copying and
    # pasting by hand, so the old two spans are gone.
    ("AccountAddMicrosoft", "copy the link"),
    (
        "AccountAddMicrosoft",
        " and paste it into the browser. To finish signing in on another device, ",
    ),
    # The modpack import reads five formats now, so its two failure sentences
    # stopped naming the CurseForge API.
    (
        "ModpackImport",
        "The CurseForge API could not be reached. Check your connection, then retry.",
    ),
    (
        "ModpackImport",
        "The pack author disabled third-party downloads for these files. Continue without them, or cancel and download them manually.",
    ),
    # The task centre's import card no longer says "Installing modpack".
    ("TaskText", "Installing modpack {}"),
    # The launch button's dropdown is gone: its one entry moved into the instance
    # settings as a repair that only installs.
    ("InstanceSummary", "Repair game and launch"),
    # A launch is not a task card any more: it waits on its own screen, which
    # carries the sentence below.
    ("TaskText", "Launching {}"),
    # Selecting an instance in the command palette now opens its operations
    # sub-menu instead of switching to it, so the "Switch to" hint is gone.
    ("CommandText", "Switch to"),
    # The notification centre now draws one body line instead of a title and a
    # message, so the per-kind titles and the old generic fallbacks are gone.
    # The crash notice is the one exception: it adds a title above its body (see
    # `NotificationText.notification-title`).
    ("NotificationText", "Launcher update ready"),
    ("NotificationText", "Task failed"),
    ("NotificationText", "Task cancelled"),
    # A cancel is the user's own click, so it posts no notice any more.
    ("NotificationText", "The task was cancelled"),
    ("NotificationText", "Minecraft task finished"),
    ("NotificationText", "Notification"),
    ("NotificationText", "Setup skipped"),
    ("NotificationText", "You can reopen the setup wizard from Settings."),
    # The update-applied card names the new version and the release notes on
    # two paragraphs; the old one-liner is dropped below.
    (
        "NotificationText",
        "Conic Launcher has been updated to version {}. Click here to view the release notes",
    ),
    # The Minecraft version reminder is a notification now, not a dialog.
    (
        "SettingsAccessibility",
        "Show a reminder dialog when a Minecraft release is published",
    ),
    (
        "SettingsAccessibility",
        "Show a reminder dialog when a Minecraft snapshot is published",
    ),
    # The modpack confirm dialog's button now says "Install anyway".
    ("ModpackImport", "Continue without them"),
    # The crash overlay's title now names the surface ("Crash report"), since
    # the notification carries the "did not exit normally" message.
    ("CrashView", "Game crashed"),
    # "Possible mods" framed stack-trace tokens as culprits; they are only
    # keywords worth checking.
    ("CrashView", "Possible mods:"),
    # The crash panel no longer draws a heading for the matched rules, and the
    # manual-debug rule is hidden when its label repeats the summary above.
    ("CrashText", "Detected issues"),
    ("CrashText", "Debug crash"),
    ("CrashText", "Launcher {} · Heap {} / RAM {} · Java {}"),
    # The credits dialog has neither its explanatory line, nor section headings,
    # nor a tag on the typefaces; its rows are drawn in `LicensesDialog` itself
    # rather than in a component of their own.
    (
        "LicensesDialog",
        "Conic Launcher is built on these projects. Click a row to open the project's page.",
    ),
    ("LicensesDialog", "Libraries"),
    ("LicensesDialog", "Fonts"),
    ("LicenseList", "License not declared"),
    # The credits row in the About section has no description of its own.
    ("SettingsAbout", "Open source projects"),
    (
        "SettingsAbout",
        "The {} projects Conic Launcher is built on, each with the license it carries",
    ),
    # A dialog whose scrim dismisses it carries no button for the same job.
    ("LicensesDialog", "Close"),
    ("CreateInstance", "Cancel"),
    ("MinecraftChoose", "Cancel"),
    ("Multiplayer", "Close"),
    ("Multiplayer", "Hide window (connection stays open)"),
    # The lists answer with their own categories now, and the ones below are no
    # longer among the slugs either platform offers; the words that survive live
    # on under `ContentText.category`.
    ("CategoryResourcepacksCurseforge", "Blocks"),
    ("CategoryResourcepacksCurseforge", "Crafted"),
    ("CategoryResourcepacksCurseforge", "Environment"),
    ("CategoryResourcepacksCurseforge", "GUI"),
    ("CategoryResourcepacksCurseforge", "Gameplay"),
    ("CategoryResourcepacksCurseforge", "Items"),
    ("CategoryResourcepacksCurseforge", "Mobs"),
    ("CategoryResourcepacksCurseforge", "RPG"),
    ("CategoryResourcepacksCurseforge", "Semi-Realistic"),
    ("CategoryResourcepacksCurseforge", "Simple"),
    ("CategoryResourcepacksCurseforge", "Sound"),
    ("CategoryResourcepacksCurseforge", "Themed"),
    ("CategoryResourcepacksCurseforge", "Weather"),
    ("CategoryResourcepacksCurseforge", "World Generation"),
    ("CategoryResourcepacksModrinth", "128x"),
    ("CategoryResourcepacksModrinth", "16x"),
    ("CategoryResourcepacksModrinth", "256x"),
    ("CategoryResourcepacksModrinth", "32x"),
    ("CategoryResourcepacksModrinth", "64x"),
    ("CategoryResourcepacksModrinth", "Anime"),
    ("CategoryResourcepacksModrinth", "Cartoon"),
    ("CategoryResourcepacksModrinth", "Classic"),
    ("CategoryResourcepacksModrinth", "Dark"),
    ("CategoryResourcepacksModrinth", "Faithful"),
    ("CategoryResourcepacksModrinth", "Medieval"),
    ("CategoryResourcepacksModrinth", "Modern"),
    ("CategoryResourcepacksModrinth", "Other"),
    ("CategoryResourcepacksModrinth", "Photorealistic"),
    ("CategoryResourcepacksModrinth", "Pixel Art"),
    ("CategoryResourcepacksModrinth", "Semi-Realistic"),
    ("CategoryResourcepacksModrinth", "Simple"),
    ("CategoryResourcepacksModrinth", "Vanilla Plus"),
    # The settings rows that now say what they control on the title alone: a row
    # whose title carries the meaning drops its description. The three rows the
    # same pass renamed are dropped here under their old wording; their new
    # msgids are in `SAVE_TAGS`.
    ("SettingsGeneral", "Automatically download and install updates when available"),
    ("SettingsGeneral", "The setup wizard guides you through basic launcher settings"),
    (
        "SettingsAppearance",
        "Select an image as the launcher background. Instance backgrounds take priority",
    ),
    ("SettingsAppearance", "When disabled, the background no longer moves with the mouse"),
    ("SettingsAppearance", "Background parallax"),
    ("SettingsAudio", "Play background music in the launcher."),
    ("SettingsAudio", "Resume the last track and its progress when the application starts."),
    ("SettingsAudio", "Show audio visualization at the bottom of the game page."),
    ("SettingsAudio", "Automatically pause background music when the game finishes launching."),
    ("SettingsAudio", "Audio visualizer"),
    ("SettingsGame", "Window size"),
    ("SettingsGame", "Initial game window size"),
    # The memory row no longer explains when the manual cap applies: the row
    # beside it already owns auto-allocation, so the second half of the
    # sentence restated a control on screen.
    (
        "SettingsGame",
        "Manually set the maximum Java heap size. Takes effect when auto-allocation is disabled",
    ),
    (
        "InstanceSettings",
        "Manually set the maximum Java heap size. Takes effect when auto-allocation is disabled",
    ),
    # The Java runtime list is a permission now, so its heading says what the
    # switches allow instead of explaining the disabled state.
    ("SettingsJvm", "Manage installed Java runtimes"),
    (
        "SettingsJvm",
        "Disabling a Java installation prevents the launcher from using it to launch the game",
    ),
    # The download options say everything on their titles now, the mirror row is
    # gone, and the speed floor is enforced by the field rather than explained.
    (
        "SettingsDownload",
        "Limit the number of simultaneous connections to servers. Only applies to downloads during installation. Setting too high may reduce speed!",
    ),
    (
        "SettingsDownload",
        "Limit download speed. Only applies to downloads during installation. Must be greater than 1024 to take effect. Set to 0 to disable",
    ),
    ("SettingsDownload", "Mirror servers"),
    ("SettingsDownload", "Download game files from alternative sources"),
    # The proxy and high-contrast rows explain nothing any more: the switch is
    # the whole setting in both, and the speed row's title lost its unit now
    # that the readout carries one.
    ("SettingsDownload", "Currently only proxy via environment variables is supported"),
    (
        "SettingsAccessibility",
        "Enable high contrast mode for the current theme (if available)",
    ),
    ("SettingsDownload", "Max download speed (B/s)"),
    # The download options are one switch and one slider now: the connection
    # count and the separate speed-limit switch are gone, and the appearance
    # row is "Background dim" rather than an image darkness.
    ("SettingsDownload", "Max connections"),
    ("SettingsDownload", "Limit download speed"),
    ("SettingsGame", "The launcher will not attempt to verify or repair game files before launching"),
    ("SettingsAppearance", "Background image darkness"),
    ("InstanceSettings", "The launcher will not attempt to verify or repair game files before launching"),
    ("InstanceSettings", "Background image darkness"),
    # The two version reminders became one choice, so their titles and the
    # sentences that explained them are gone.
    ("SettingsAccessibility", "Release update reminder"),
    ("SettingsAccessibility", "Snapshot update reminder"),
    ("SettingsAccessibility", "Show a notification when a Minecraft release is published"),
    ("SettingsAccessibility", "Show a notification when a Minecraft snapshot is published"),
}

# ---------------------------------------------------------------------------
# New entries. `msgid` is the English source, which is also the `@tr()` argument.
# The keys are `(context, msgid)`.
# ---------------------------------------------------------------------------

SAVE_TAGS = {
    # The appearance settings' group that picks the Catppuccin flavor. The
    # translations are the ones the entry carried under the old "Palette"
    # title, kept verbatim: every one of them still describes the control.
    "SettingsAppearance": {
        "Theme": {
            "zh_CN": "调色板",
            "zh_TW": "調色盤",
            "ja_JP": "パレット",
            "ko_KR": "색 구성표",
            "de_DE": "Farbschema",
            "fr_FR": "Palette",
            "es_ES": "Esquema de colores",
            "pt_BR": "Paleta de cores",
            "ru_RU": "Цветовая схема",
            "tr_TR": "Renk şeması",
            "pl_PL": "Paleta",
        },
    },
    # The title bar's search field, which opens the quick-actions palette.
    "App": {
        "Action": {
            "zh_CN": "快速操作",
            "zh_TW": "快速操作",
            "ja_JP": "アクション",
            "ko_KR": "작업",
            "de_DE": "Aktion",
            "fr_FR": "Action",
            "es_ES": "Acción",
            "pt_BR": "Ação",
            "ru_RU": "Действие",
            "tr_TR": "Eylem",
            "pl_PL": "Akcja",
        },
    },
    # The add-account dialog's title.
    "AccountAdd": {
        "Sign in": {
            "zh_CN": "登录",
            "zh_TW": "登入",
            "ja_JP": "ログイン",
            "ko_KR": "로그인",
            "de_DE": "Anmelden",
            "fr_FR": "Se connecter",
            "es_ES": "Iniciar sesión",
            "pt_BR": "Entrar",
            "ru_RU": "Войти",
            "tr_TR": "Giriş yap",
            "pl_PL": "Zaloguj się",
        },
    },
    # The browser flow's paragraphs and the two copy hints. "Copied!" is already
    # catalogued under this context by hand; only the strings this change
    # introduces are listed.
    "AccountAddMicrosoft": {
        "click to copy the link below": {
            "zh_CN": "点击复制下面的链接",
            "zh_TW": "點擊複製下面的連結",
            "ja_JP": "以下のリンクをクリックしてコピー",
            "ko_KR": "아래 링크를 클릭하여 복사",
            "de_DE": "den Link unten anklicken, um ihn zu kopieren",
            "fr_FR": "cliquer pour copier le lien ci-dessous",
            "es_ES": "hacer clic para copiar el enlace de abajo",
            "pt_BR": "clicar para copiar o link abaixo",
            "ru_RU": "нажать, чтобы скопировать ссылку ниже",
            "tr_TR": "kopyalamak için tıklayın",
            "pl_PL": "kliknąć, aby skopiować link poniżej",
        },
        ". To finish signing in on another device, ": {
            "zh_CN": "。若要在其他设备上完成登录步骤，请 ",
            "zh_TW": "。若要在其他裝置上完成登入步驟，請 ",
            "ja_JP": "することもできます。別のデバイスで完了するには、",
            "ko_KR": "할 수도 있습니다. 다른 기기에서 마치려면 ",
            "de_DE": ". Um die Anmeldung auf einem anderen Gerät abzuschließen, ",
            "fr_FR": ". Pour terminer la connexion sur un autre appareil, ",
            "es_ES": ". Para terminar de iniciar sesión en otro dispositivo, ",
            "pt_BR": ". Para concluir o login em outro dispositivo, ",
            "ru_RU": ". Чтобы завершить вход на другом устройстве, ",
            "tr_TR": ". Başka bir cihazda tamamlamak için ",
            "pl_PL": ". Aby dokończyć logowanie na innym urządzeniu, ",
        },
        "Click to copy": {
            "zh_CN": "点击复制",
            "zh_TW": "點擊複製",
            "ja_JP": "クリックしてコピー",
            "ko_KR": "클릭하여 복사",
            "de_DE": "Zum Kopieren klicken",
            "fr_FR": "Cliquer pour copier",
            "es_ES": "Haz clic para copiar",
            "pt_BR": "Clique para copiar",
            "ru_RU": "Нажмите, чтобы скопировать",
            "tr_TR": "Kopyalamak için tıklayın",
            "pl_PL": "Kliknij, aby skopiować",
        },
    },
    # The wizard's storage step, and the label on the button that leaves it.
    "SetupStorage": {
        "Data storage": {
            "zh_CN": "数据存储",
            "zh_TW": "資料儲存",
            "ja_JP": "データの保存先",
            "ko_KR": "데이터 저장소",
            "de_DE": "Datenspeicher",
            "fr_FR": "Stockage des données",
            "es_ES": "Almacenamiento de datos",
            "pt_BR": "Armazenamento de dados",
            "ru_RU": "Хранилище данных",
            "tr_TR": "Veri depolama",
            "pl_PL": "Przechowywanie danych",
        },
        "Choose where Conic Launcher keeps its data. You can change this later in Settings.": {
            "zh_CN": "选择 Conic Launcher 保存数据的位置。你可以稍后在设置中更改。",
            "zh_TW": "選擇 Conic Launcher 儲存資料的位置。你可以稍後在設定中變更。",
            "ja_JP": "Conic Launcher がデータを保存する場所を選択します。後で設定から変更できます。",
            "ko_KR": "Conic Launcher가 데이터를 저장할 위치를 선택하세요. 나중에 설정에서 변경할 수 있습니다.",
            "de_DE": "Wähle, wo Conic Launcher seine Daten speichert. Du kannst das später in den Einstellungen ändern.",
            "fr_FR": "Choisissez où Conic Launcher conserve ses données. Vous pourrez modifier cela plus tard dans les paramètres.",
            "es_ES": "Elige dónde guarda Conic Launcher sus datos. Puedes cambiarlo más tarde en los ajustes.",
            "pt_BR": "Escolha onde o Conic Launcher guarda seus dados. Você pode alterar isso depois nas configurações.",
            "ru_RU": "Выберите, где Conic Launcher хранит свои данные. Это можно изменить позже в настройках.",
            "tr_TR": "Conic Launcher'ın verilerini nerede saklayacağını seçin. Bunu daha sonra Ayarlar'dan değiştirebilirsiniz.",
            "pl_PL": "Wybierz, gdzie Conic Launcher przechowuje swoje dane. Możesz to zmienić później w ustawieniach.",
        },
        "Launcher data": {
            "zh_CN": "启动器数据",
            "zh_TW": "啟動器資料",
            "ja_JP": "ランチャーのデータ",
            "ko_KR": "런처 데이터",
            "de_DE": "Launcher-Daten",
            "fr_FR": "Données du launcher",
            "es_ES": "Datos del launcher",
            "pt_BR": "Dados do launcher",
            "ru_RU": "Данные лаунчера",
            "tr_TR": "Başlatıcı verileri",
            "pl_PL": "Dane launchera",
        },
        "Minecraft install": {
            "zh_CN": "Minecraft 安装",
            "zh_TW": "Minecraft 安裝",
            "ja_JP": "Minecraft インストール",
            "ko_KR": "Minecraft 설치",
            "de_DE": "Minecraft-Installation",
            "fr_FR": "Installation de Minecraft",
            "es_ES": "Instalación de Minecraft",
            "pt_BR": "Instalação do Minecraft",
            "ru_RU": "Установка Minecraft",
            "tr_TR": "Minecraft kurulumu",
            "pl_PL": "Instalacja Minecraft",
        },
        "Instances and game data": {
            "zh_CN": "实例与游戏数据",
            "zh_TW": "實例與遊戲資料",
            "ja_JP": "インスタンスとゲームデータ",
            "ko_KR": "인스턴스 및 게임 데이터",
            "de_DE": "Instanzen und Spieldaten",
            "fr_FR": "Instances et données de jeu",
            "es_ES": "Instancias y datos del juego",
            "pt_BR": "Instâncias e dados do jogo",
            "ru_RU": "Сборки и игровые данные",
            "tr_TR": "Örnekler ve oyun verileri",
            "pl_PL": "Instancje i dane gry",
        },
    },
    "SetupView": {
        "Next (Color scheme)": {
            "zh_CN": "下一步（配色方案）",
            "zh_TW": "下一步（配色方案）",
            "ja_JP": "次へ（カラースキーム）",
            "ko_KR": "다음 (색 구성표)",
            "de_DE": "Weiter (Farbschema)",
            "fr_FR": "Suivant (Schéma de couleurs)",
            "es_ES": "Siguiente (Esquema de color)",
            "pt_BR": "Avançar (Esquema de cores)",
            "ru_RU": "Далее (Цветовая схема)",
            "tr_TR": "İleri (Renk şeması)",
            "pl_PL": "Dalej (Schemat kolorów)",
        },
    },
    # Settings → Data storage, and the restart prompt a change raises.
    "SettingsGeneral": {
        "Data storage": {
            "zh_CN": "数据存储",
            "zh_TW": "資料儲存",
            "ja_JP": "データの保存先",
            "ko_KR": "데이터 저장소",
            "de_DE": "Datenspeicher",
            "fr_FR": "Stockage des données",
            "es_ES": "Almacenamiento de datos",
            "pt_BR": "Armazenamento de dados",
            "ru_RU": "Хранилище данных",
            "tr_TR": "Veri depolama",
            "pl_PL": "Przechowywanie danych",
        },
        "Launcher data": {
            "zh_CN": "启动器数据",
            "zh_TW": "啟動器資料",
            "ja_JP": "ランチャーのデータ",
            "ko_KR": "런처 데이터",
            "de_DE": "Launcher-Daten",
            "fr_FR": "Données du launcher",
            "es_ES": "Datos del launcher",
            "pt_BR": "Dados do launcher",
            "ru_RU": "Данные лаунчера",
            "tr_TR": "Başlatıcı verileri",
            "pl_PL": "Dane launchera",
        },
        "Minecraft install": {
            "zh_CN": "Minecraft 安装",
            "zh_TW": "Minecraft 安裝",
            "ja_JP": "Minecraft インストール",
            "ko_KR": "Minecraft 설치",
            "de_DE": "Minecraft-Installation",
            "fr_FR": "Installation de Minecraft",
            "es_ES": "Instalación de Minecraft",
            "pt_BR": "Instalação do Minecraft",
            "ru_RU": "Установка Minecraft",
            "tr_TR": "Minecraft kurulumu",
            "pl_PL": "Instalacja Minecraft",
        },
        "Instances and game data": {
            "zh_CN": "实例与游戏数据",
            "zh_TW": "實例與遊戲資料",
            "ja_JP": "インスタンスとゲームデータ",
            "ko_KR": "인스턴스 및 게임 데이터",
            "de_DE": "Instanzen und Spieldaten",
            "fr_FR": "Instances et données de jeu",
            "es_ES": "Instancias y datos del juego",
            "pt_BR": "Instâncias e dados do jogo",
            "ru_RU": "Сборки и игровые данные",
            "tr_TR": "Örnekler ve oyun verileri",
            "pl_PL": "Instancje i dane gry",
        },
    },
    "RestartRequired": {
        "Restart required": {
            "zh_CN": "需要重启",
            "zh_TW": "需要重新啟動",
            "ja_JP": "再起動が必要です",
            "ko_KR": "재시작 필요",
            "de_DE": "Neustart erforderlich",
            "fr_FR": "Redémarrage requis",
            "es_ES": "Reinicio necesario",
            "pt_BR": "Reinicialização necessária",
            "ru_RU": "Требуется перезапуск",
            "tr_TR": "Yeniden başlatma gerekli",
            "pl_PL": "Wymagane ponowne uruchomienie",
        },
        "The launcher must restart before the new storage location is used.": {
            "zh_CN": "必须重启启动器才能使用新的存储位置。",
            "zh_TW": "必須重新啟動啟動器才能使用新的儲存位置。",
            "ja_JP": "新しい保存先を使用するには、ランチャーを再起動する必要があります。",
            "ko_KR": "새 저장 위치를 사용하려면 런처를 다시 시작해야 합니다.",
            "de_DE": "Der Launcher muss neu gestartet werden, bevor der neue Speicherort verwendet wird.",
            "fr_FR": "Le launcher doit redémarrer avant que le nouvel emplacement de stockage soit utilisé.",
            "es_ES": "El launcher debe reiniciarse antes de usar la nueva ubicación de almacenamiento.",
            "pt_BR": "O launcher precisa ser reiniciado antes que o novo local de armazenamento seja usado.",
            "ru_RU": "Лаунчер необходимо перезапустить, чтобы использовать новое расположение.",
            "tr_TR": "Yeni depolama konumunun kullanılması için başlatıcının yeniden başlatılması gerekir.",
            "pl_PL": "Launcher musi zostać ponownie uruchomiony, zanim nowa lokalizacja magazynu zostanie użyta.",
        },
        "Later": {
            "zh_CN": "稍后",
            "zh_TW": "稍後",
            "ja_JP": "後で",
            "ko_KR": "나중에",
            "de_DE": "Später",
            "fr_FR": "Plus tard",
            "es_ES": "Más tarde",
            "pt_BR": "Mais tarde",
            "ru_RU": "Позже",
            "tr_TR": "Daha sonra",
            "pl_PL": "Później",
        },
        "Restart now": {
            "zh_CN": "立即重启",
            "zh_TW": "立即重新啟動",
            "ja_JP": "今すぐ再起動",
            "ko_KR": "지금 재시작",
            "de_DE": "Jetzt neu starten",
            "fr_FR": "Redémarrer maintenant",
            "es_ES": "Reiniciar ahora",
            "pt_BR": "Reiniciar agora",
            "ru_RU": "Перезапустить сейчас",
            "tr_TR": "Şimdi yeniden başlat",
            "pl_PL": "Uruchom ponownie teraz",
        },
    },
    "ContentText": {
        "Survival": {
            "zh_CN": "生存",
            "zh_TW": "生存",
            "ja_JP": "サバイバル",
            "ko_KR": "서바이벌",
            "de_DE": "Überleben",
            "fr_FR": "Survie",
            "es_ES": "Supervivencia",
            "pt_BR": "Sobrevivência",
            "ru_RU": "Выживание",
            "tr_TR": "Hayatta Kalma",
            "pl_PL": "Przetrwanie",
        },
        "Creative": {
            "zh_CN": "创造",
            "zh_TW": "創造",
            "ja_JP": "クリエイティブ",
            "ko_KR": "크리에이티브",
            "de_DE": "Kreativ",
            "fr_FR": "Créatif",
            "es_ES": "Creativo",
            "pt_BR": "Criativo",
            "ru_RU": "Творческий",
            "tr_TR": "Yaratıcı",
            "pl_PL": "Kreatywny",
        },
        "Adventure": {
            "zh_CN": "冒险",
            "zh_TW": "冒險",
            "ja_JP": "アドベンチャー",
            "ko_KR": "어드벤처",
            "de_DE": "Abenteuer",
            "fr_FR": "Aventure",
            "es_ES": "Aventura",
            "pt_BR": "Aventura",
            "ru_RU": "Приключение",
            "tr_TR": "Macera",
            "pl_PL": "Przygodowy",
        },
        "Spectator": {
            "zh_CN": "旁观",
            "zh_TW": "旁觀",
            "ja_JP": "スペクテイター",
            "ko_KR": "관전자",
            "de_DE": "Zuschauer",
            "fr_FR": "Spectateur",
            "es_ES": "Espectador",
            "pt_BR": "Espectador",
            "ru_RU": "Наблюдатель",
            "tr_TR": "İzleyici",
            "pl_PL": "Obserwator",
        },
        "Cheats": {
            "zh_CN": "作弊",
            "zh_TW": "作弊",
            "ja_JP": "チート",
            "ko_KR": "치트",
            "de_DE": "Cheats",
            "fr_FR": "Triche",
            "es_ES": "Trucos",
            "pt_BR": "Truques",
            "ru_RU": "Читы",
            "tr_TR": "Hileler",
            "pl_PL": "Oszustwa",
        },
    },
    "InstancesList": {
        "No matching instances": {
            "zh_CN": "没有匹配的实例",
            "zh_TW": "沒有符合條件的實例",
            "ja_JP": "一致するインスタンスがありません",
            "ko_KR": "일치하는 인스턴스가 없습니다",
            "de_DE": "Keine passenden Instanzen",
            "fr_FR": "Aucune instance correspondante",
            "es_ES": "No hay instancias que coincidan",
            "pt_BR": "Nenhuma instância correspondente",
            "ru_RU": "Нет подходящих сборок",
            "tr_TR": "Eşleşen örnek yok",
            "pl_PL": "Brak pasujących instancji",
        },
        "Consider creating a new instance": {
            "zh_CN": "考虑创建一个新实例",
            "zh_TW": "考慮建立一個新實例",
            "ja_JP": "新しいインスタンスを作成してみましょう",
            "ko_KR": "새 인스턴스를 만들어 보세요",
            "de_DE": "Lege gegebenenfalls eine neue Instanz an",
            "fr_FR": "Envisagez de créer une nouvelle instance",
            "es_ES": "Considera crear una nueva instancia",
            "pt_BR": "Considere criar uma nova instância",
            "ru_RU": "Попробуйте создать новую сборку",
            "tr_TR": "Yeni bir örnek oluşturmayı düşünebilirsiniz",
            "pl_PL": "Rozważ utworzenie nowej instancji",
        },
    },
    # The four launch error dialogs, catalogued with their Chinese source
    # sentences; `ConfirmDeleteInstance` is catalogued the same way.
    "LaunchDialogs": {
        "To launch the game, you must have added at least one account": {
            "zh_CN": "要启动游戏，你必须至少已添加一个帐户",
            "zh_TW": "要啟動遊戲，你必須至少已新增一個帳戶",
            "ja_JP": "ゲームを起動するには、少なくとも1つのアカウントを追加する必要があります",
            "ko_KR": "게임을 실행하려면 계정을 하나 이상 추가해야 합니다",
            "de_DE": "Um das Spiel zu starten, musst du mindestens ein Konto hinzugefügt haben",
            "fr_FR": "Pour lancer le jeu, vous devez avoir ajouté au moins un compte",
            "es_ES": "Para lanzar el juego, debes haber añadido al menos una cuenta",
            "pt_BR": "Para iniciar o jogo, você precisa ter adicionado pelo menos uma conta",
            "ru_RU": "Чтобы запустить игру, нужно добавить хотя бы один аккаунт",
            "tr_TR": "Oyunu başlatmak için en az bir hesap eklemiş olmalısın",
            "pl_PL": "Aby uruchomić grę, musisz dodać co najmniej jedno konto",
        },
        "To launch the game, you must have added at least one Microsoft account": {
            "zh_CN": "要启动游戏，你必须至少已添加一个微软账户",
            "zh_TW": "要啟動遊戲，你必須至少已新增一個 Microsoft 帳戶",
            "ja_JP": "ゲームを起動するには、少なくとも1つの Microsoft アカウントを追加する必要があります",
            "ko_KR": "게임을 실행하려면 Microsoft 계정을 하나 이상 추가해야 합니다",
            "de_DE": "Um das Spiel zu starten, musst du mindestens ein Microsoft-Konto hinzugefügt haben",
            "fr_FR": "Pour lancer le jeu, vous devez avoir ajouté au moins un compte Microsoft",
            "es_ES": "Para lanzar el juego, debes haber añadido al menos una cuenta de Microsoft",
            "pt_BR": "Para iniciar o jogo, você precisa ter adicionado pelo menos uma conta da Microsoft",
            "ru_RU": "Чтобы запустить игру, нужно добавить хотя бы один аккаунт Microsoft",
            "tr_TR": "Oyunu başlatmak için en az bir Microsoft hesabı eklemiş olmalısın",
            "pl_PL": "Aby uruchomić grę, musisz dodać co najmniej jedno konto Microsoft",
        },
        "Failed to refresh the account. Check your network connection and try again, or log in to the account again": {
            "zh_CN": "刷新账户失败，请检查网络连接后重试，或重新登录该账户",
            "zh_TW": "重新整理帳戶失敗，請檢查網路連線後重試，或重新登入該帳戶",
            "ja_JP": "アカウントの更新に失敗しました。ネットワーク接続を確認して再試行するか、もう一度ログインしてください",
            "ko_KR": "계정을 새로 고치지 못했습니다. 네트워크 연결을 확인한 후 다시 시도하거나 계정에 다시 로그인하세요",
            "de_DE": "Das Konto konnte nicht aktualisiert werden. Prüfe die Netzwerkverbindung und versuche es erneut, oder melde dich erneut am Konto an",
            "fr_FR": "Échec de l'actualisation du compte. Vérifie ta connexion réseau et réessaie, ou reconnecte-toi au compte",
            "es_ES": "No se pudo refrescar la cuenta. Comprueba tu conexión de red e inténtalo de nuevo, o vuelve a iniciar sesión en la cuenta",
            "pt_BR": "Falha ao atualizar a conta. Verifique sua conexão com a internet e tente novamente, ou entre na conta novamente",
            "ru_RU": "Не удалось обновить аккаунт. Проверьте подключение к сети и повторите попытку или войдите в аккаунт заново",
            "tr_TR": "Hesap yenilenemedi. Ağ bağlantını kontrol edip yeniden dene ya da hesaba yeniden giriş yap",
            "pl_PL": "Nie udało się odświeżyć konta. Sprawdź połączenie sieciowe i spróbuj ponownie albo zaloguj się ponownie",
        },
        "Could not find a suitable Java runtime": {
            "zh_CN": "无法找到最合适的 Java 运行环境",
            "zh_TW": "無法找到最合適的 Java 執行環境",
            "ja_JP": "適切な Java ランタイムが見つかりませんでした",
            "ko_KR": "적절한 Java 런타임을 찾을 수 없습니다",
            "de_DE": "Es konnte keine passende Java-Laufzeitumgebung gefunden werden",
            "fr_FR": "Aucune version de Java adaptée n'a été trouvée",
            "es_ES": "No se pudo encontrar un entorno de Java adecuado",
            "pt_BR": "Não foi encontrado um ambiente Java adequado",
            "ru_RU": "Подходящая среда Java не найдена",
            "tr_TR": "Uygun bir Java çalışma zamanı bulunamadı",
            "pl_PL": "Nie znaleziono odpowiedniego środowiska uruchomieniowego Javy",
        },
        "You can set one manually in the instance settings": {
            "zh_CN": "你可以在实例设置中手动指定一个",
            "zh_TW": "你可以在實例設定中手動指定一個",
            "ja_JP": "インスタンス設定でを手動で指定できます",
            "ko_KR": "인스턴스 설정에서 직접 지정할 수 있습니다",
            "de_DE": "Du kannst sie in den Instanzeinstellungen manuell festlegen",
            "fr_FR": "Tu peux en définir une manuellement dans les paramètres de l'instance",
            "es_ES": "Puedes definir una manualmente en los ajustes de la instancia",
            "pt_BR": "Você pode definir uma manualmente nas configurações da instância",
            "ru_RU": "Её можно указать вручную в настройках сборки",
            "tr_TR": "Örnek ayarlarından elle bir tane belirtebilirsin",
            "pl_PL": "Możesz ją wskazać ręcznie w ustawieniach instancji",
        },
        "Cancel launch": {
            "zh_CN": "取消启动",
            "zh_TW": "取消啟動",
            "ja_JP": "起動をキャンセル",
            "ko_KR": "실행 취소",
            "de_DE": "Start abbrechen",
            "fr_FR": "Annuler le lancement",
            "es_ES": "Cancelar el inicio",
            "pt_BR": "Cancelar início",
            "ru_RU": "Отменить запуск",
            "tr_TR": "Başlatmayı iptal et",
            "pl_PL": "Anuluj uruchamianie",
        },
    },
    # The save and the running task, whose source sentences are Chinese and
    # which had never been internationalized.
    "ConfirmDeleteSave": {
        "是否确认删除存档「{}」？": {
            "en_US": "Delete the save “{}”?",
            "zh_TW": "是否確認刪除存檔「{}」？",
            "ja_JP": "セーブ「{}」を削除してもよろしいですか？",
            "ko_KR": "세ave 「{}」을(를) 삭제할까요?".replace("セave ", "저장 "),
            "de_DE": "Speicherstand „{}“ löschen?",
            "fr_FR": "Supprimer la sauvegarde « {} » ?",
            "es_ES": "¿Eliminar la partida «{}»?",
            "pt_BR": "Excluir o salvamento “{}”?",
            "ru_RU": "Удалить сохранение «{}»?",
            "tr_TR": "“{}” kaydı silinsin mi?",
            "pl_PL": "Usunąć zapis „{}”?",
        },
        "存档文件夹将永久删除，这是最后的反悔机会": {
            "en_US": "The save folder will be deleted permanently — this is your last chance to change your mind",
            "zh_TW": "存檔資料夾將永久刪除，這是最後的反悔機會",
            "ja_JP": "セーブフォルダは完全に削除されます。これは最後の一度です",
            "ko_KR": "세이브 폴더가 영구적으로 삭제됩니다. 마지막으로 취소할 수 있는 기회입니다",
            "de_DE": "Der Speicherordner wird endgültig gelöscht — dies ist deine letzte Chance, es dir anders zu überlegen",
            "fr_FR": "Le dossier de sauvegarde sera définitivement supprimé — c'est ta dernière chance de changer d'avis",
            "es_ES": "La carpeta de la partida se eliminará de forma permanente: esta es tu última oportunidad de arrepentirte",
            "pt_BR": "A pasta do salvamento será excluída permanentemente — esta é sua última chance de mudar de ideia",
            "ru_RU": "Папка сохранения будет удалена безвозвратно — это последняя возможность передумать",
            "tr_TR": "Kayıt klasörü kalıcı olarak silinecek — fikrini değiştirmek için son şansın",
            "pl_PL": "Folder zapisu zostanie trwale usunięty — to ostatnia szansa na zmianę zdania",
        },
        "稍等一下...": {
            "en_US": "Wait a moment…",
            "zh_TW": "稍等一下...",
            "ja_JP": "少しだけ待って…",
            "ko_KR": "잠시만 기다려요…",
            "de_DE": "Warte kurz…",
            "fr_FR": "Attends un instant…",
            "es_ES": "Espera un momento…",
            "pt_BR": "Espere um momento…",
            "ru_RU": "Подождите…",
            "tr_TR": "Biraz bekle…",
            "pl_PL": "Chwilka…",
        },
        "确认删除": {
            "en_US": "Confirm delete",
            "zh_TW": "確認刪除",
            "ja_JP": "削除する",
            "ko_KR": "삭제 확인",
            "de_DE": "Löschen bestätigen",
            "fr_FR": "Confirmer la suppression",
            "es_ES": "Confirmar el borrado",
            "pt_BR": "Confirmar exclusão",
            "ru_RU": "Подтвердить удаление",
            "tr_TR": "Silmeyi onayla",
            "pl_PL": "Potwierdź usunięcie",
        },
    },
    "ConfirmQuitApp": {
        "正在进行的任务将被中止，你确定要退出吗？": {
            "en_US": "The task in progress will be aborted. Are you sure you want to quit?",
            "zh_TW": "正在進行的任務將被中止，你確定要退出嗎？",
            "ja_JP": "実行中のタスクは中止されます。終了してもよろしいですか？",
            "ko_KR": "진행 중인 작업이 중단됩니다. 종료하시겠습니까?",
            "de_DE": "Die laufende Aufgabe wird abgebrochen. Willst du das wirklich beenden?",
            "fr_FR": "La tâche en cours sera interrompue. Es-tu sûr de vouloir quitter ?",
            "es_ES": "La tarea en curso se interrumpirá. ¿Seguro que quieres salir?",
            "pt_BR": "A tarefa em andamento será interrompida. Tem certeza de que deseja sair?",
            "ru_RU": "Текущая задача будет прервана. Вы уверены, что хотите выйти?",
            "tr_TR": "Devam eden görev iptal edilecek. Çıkmak istediğinizden emin misiniz?",
            "pl_PL": "Trwające zadanie zostanie przerwane. Czy na pewno chcesz wyjść?",
        },
        "最后的反悔机会": {
            "en_US": "This is your last chance to change your mind",
            "zh_TW": "最後的反悔機會",
            "ja_JP": "これは最後の一度です",
            "ko_KR": "마지막으로 취소할 수 있는 기회입니다",
            "de_DE": "Das ist deine letzte Chance, es dir anders zu überlegen",
            "fr_FR": "C'est ta dernière chance de changer d'avis",
            "es_ES": "Esta es tu última oportunidad de arrepentirte",
            "pt_BR": "Esta é sua última chance de mudar de ideia",
            "ru_RU": "Это последняя возможность передумать",
            "tr_TR": "Fikrini değiştirmek için son şansın",
            "pl_PL": "To ostatnia szansa na zmianę zdania",
        },
        "稍等一下...": {
            "en_US": "Wait a moment…",
            "zh_TW": "稍等一下...",
            "ja_JP": "少しだけ待って…",
            "ko_KR": "잠시만 기다려요…",
            "de_DE": "Warte kurz…",
            "fr_FR": "Attends un instant…",
            "es_ES": "Espera un momento…",
            "pt_BR": "Espere um momento…",
            "ru_RU": "Подождите…",
            "tr_TR": "Biraz bekle…",
            "pl_PL": "Chwilka…",
        },
        "让我出去！": {
            "en_US": "Let me out!",
            "zh_TW": "讓我出去！",
            "ja_JP": "閉じさせて！",
            "ko_KR": "나가게 해 주세요!",
            "de_DE": "Lass mich raus!",
            "fr_FR": "Laissez-moi sortir !",
            "es_ES": "¡Déjame salir!",
            "pt_BR": "Me deixa sair!",
            "ru_RU": "Выпустите меня!",
            "tr_TR": "Beni çıkar!",
            "pl_PL": "Wypuśćcie mnie!",
        },
    },
    # The account details overlay. The English source is the msgid; `{}月` is the
    # one Chinese-source string (a month caption) and carries its own English.
    "AccountDetails": {
        "Account details": {
            "zh_CN": "账户详情",
            "zh_TW": "帳戶詳情",
            "ja_JP": "アカウントの詳細",
            "ko_KR": "계정 세부정보",
            "de_DE": "Kontodetails",
            "fr_FR": "Détails du compte",
            "es_ES": "Detalles de la cuenta",
            "pt_BR": "Detalhes da conta",
            "ru_RU": "Данные аккаунта",
            "tr_TR": "Hesap ayrıntıları",
            "pl_PL": "Szczegóły konta",
        },
        "Add account": {
            "zh_CN": "添加账户",
            "zh_TW": "新增帳戶",
            "ja_JP": "アカウントを追加",
            "ko_KR": "계정 추가",
            "de_DE": "Konto hinzufügen",
            "fr_FR": "Ajouter un compte",
            "es_ES": "Añadir cuenta",
            "pt_BR": "Adicionar conta",
            "ru_RU": "Добавить аккаунт",
            "tr_TR": "Hesap ekle",
            "pl_PL": "Dodaj konto",
        },
        "Clear skin": {
            "zh_CN": "清除皮肤",
            "zh_TW": "清除皮膚",
            "ja_JP": "スキンを消去",
            "ko_KR": "스킨 지우기",
            "de_DE": "Skin löschen",
            "fr_FR": "Effacer le skin",
            "es_ES": "Borrar skin",
            "pt_BR": "Limpar skin",
            "ru_RU": "Удалить скин",
            "tr_TR": "Skini temizle",
            "pl_PL": "Wyczyść skin",
        },
        "Delete account": {
            "zh_CN": "删除档案",
            "zh_TW": "刪除檔案",
            "ja_JP": "アカウントを削除",
            "ko_KR": "계정 삭제",
            "de_DE": "Konto löschen",
            "fr_FR": "Supprimer le compte",
            "es_ES": "Eliminar cuenta",
            "pt_BR": "Excluir conta",
            "ru_RU": "Удалить аккаунт",
            "tr_TR": "Hesabı sil",
            "pl_PL": "Usuń konto",
        },
        "Delete from Conic Launcher": {
            "zh_CN": "从 Conic Launcher 中删除档案",
            "zh_TW": "從 Conic Launcher 中刪除檔案",
            "ja_JP": "Conic Launcher から削除",
            "ko_KR": "Conic Launcher에서 삭제",
            "de_DE": "Aus Conic Launcher löschen",
            "fr_FR": "Supprimer de Conic Launcher",
            "es_ES": "Eliminar de Conic Launcher",
            "pt_BR": "Excluir do Conic Launcher",
            "ru_RU": "Удалить из Conic Launcher",
            "tr_TR": "Conic Launcher'dan sil",
            "pl_PL": "Usuń z Conic Launcher",
        },
        "Launched this account {} times in the past year": {
            "zh_CN": "过去一年使用此账户启动 {} 次游戏",
            "zh_TW": "過去一年使用此帳戶啟動 {} 次遊戲",
            "ja_JP": "過去1年間にこのアカウントで{}回起動しました",
            "ko_KR": "지난 1년간 이 계정으로 {}회 실행했습니다",
            "de_DE": "Dieses Konto wurde im letzten Jahr {} Mal gestartet",
            "fr_FR": "Ce compte a été utilisé {} fois cette année",
            "es_ES": "Esta cuenta se usó {} veces el último año",
            "pt_BR": "Esta conta foi usada {} vezes no último ano",
            "ru_RU": "Этот аккаунт запускался {} раз за год",
            "tr_TR": "Bu hesap son bir yılda {} kez başlatıldı",
            "pl_PL": "To konto uruchomiono {} razy w ciągu roku",
        },
        "Less": {
            "zh_CN": "少",
            "zh_TW": "少",
            "ja_JP": "少",
            "ko_KR": "적음",
            "de_DE": "Weniger",
            "fr_FR": "Moins",
            "es_ES": "Menos",
            "pt_BR": "Menos",
            "ru_RU": "Меньше",
            "tr_TR": "Az",
            "pl_PL": "Mniej",
        },
        "Launch activity": {
            "zh_CN": "启动统计",
            "zh_TW": "啟動統計",
            "ja_JP": "起動アクティビティ",
            "ko_KR": "실행 활동",
            "de_DE": "Startaktivität",
            "fr_FR": "Activité de lancement",
            "es_ES": "Actividad de inicio",
            "pt_BR": "Atividade de inicialização",
            "ru_RU": "Активность запусков",
            "tr_TR": "Başlatma etkinliği",
            "pl_PL": "Aktywność uruchomień",
        },
        "launched": {
            "zh_CN": "启动了",
            "zh_TW": "啟動了",
            "ja_JP": "起動",
            "ko_KR": "실행",
            "de_DE": "startete",
            "fr_FR": "a lancé",
            "es_ES": "inició",
            "pt_BR": "iniciou",
            "ru_RU": "запустил",
            "tr_TR": "başlattı",
            "pl_PL": "uruchomił",
        },
        "Microsoft (auth service)": {
            "zh_CN": "微软（认证服务）",
            "zh_TW": "微軟（認證服務）",
            "ja_JP": "Microsoft（認証サービス）",
            "ko_KR": "Microsoft(인증 서비스)",
            "de_DE": "Microsoft (Authentifizierungsdienst)",
            "fr_FR": "Microsoft (service d'authentification)",
            "es_ES": "Microsoft (servicio de autenticación)",
            "pt_BR": "Microsoft (serviço de autenticação)",
            "ru_RU": "Microsoft (служба аутентификации)",
            "tr_TR": "Microsoft (kimlik doğrulama hizmeti)",
            "pl_PL": "Microsoft (usługa uwierzytelniania)",
        },
        "Mon": {
            "zh_CN": "周一",
            "zh_TW": "週一",
            "ja_JP": "月",
            "ko_KR": "월",
            "de_DE": "Mo",
            "fr_FR": "Lun",
            "es_ES": "Lun",
            "pt_BR": "Seg",
            "ru_RU": "Пн",
            "tr_TR": "Pzt",
            "pl_PL": "Pon",
        },
        "Wed": {
            "zh_CN": "周三",
            "zh_TW": "週三",
            "ja_JP": "水",
            "ko_KR": "수",
            "de_DE": "Mi",
            "fr_FR": "Mer",
            "es_ES": "Mié",
            "pt_BR": "Qua",
            "ru_RU": "Ср",
            "tr_TR": "Çar",
            "pl_PL": "Śr",
        },
        "Fri": {
            "zh_CN": "周五",
            "zh_TW": "週五",
            "ja_JP": "金",
            "ko_KR": "금",
            "de_DE": "Fr",
            "fr_FR": "Ven",
            "es_ES": "Vie",
            "pt_BR": "Sex",
            "ru_RU": "Пт",
            "tr_TR": "Cum",
            "pl_PL": "Pt",
        },
        "More": {
            "zh_CN": "多",
            "zh_TW": "多",
            "ja_JP": "多",
            "ko_KR": "많음",
            "de_DE": "Mehr",
            "fr_FR": "Plus",
            "es_ES": "Más",
            "pt_BR": "Mais",
            "ru_RU": "Больше",
            "tr_TR": "Çok",
            "pl_PL": "Więcej",
        },
        "Never": {
            "zh_CN": "从未",
            "zh_TW": "從未",
            "ja_JP": "なし",
            "ko_KR": "없음",
            "de_DE": "Nie",
            "fr_FR": "Jamais",
            "es_ES": "Nunca",
            "pt_BR": "Nunca",
            "ru_RU": "Никогда",
            "tr_TR": "Asla",
            "pl_PL": "Nigdy",
        },
        "No account selected": {
            "zh_CN": "未选择账户",
            "zh_TW": "未選擇帳戶",
            "ja_JP": "アカウントが選択されていません",
            "ko_KR": "선택된 계정 없음",
            "de_DE": "Kein Konto ausgewählt",
            "fr_FR": "Aucun compte sélectionné",
            "es_ES": "Ninguna cuenta seleccionada",
            "pt_BR": "Nenhuma conta selecionada",
            "ru_RU": "Аккаунт не выбран",
            "tr_TR": "Hesap seçilmedi",
            "pl_PL": "Nie wybrano konta",
        },
        "No auth service (offline account)": {
            "zh_CN": "无认证服务（离线帐户）",
            "zh_TW": "無認證服務（離線帳戶）",
            "ja_JP": "認証サービスなし（オフラインアカウント）",
            "ko_KR": "인증 서비스 없음(오프라인 계정)",
            "de_DE": "Kein Authentifizierungsdienst (Offline-Konto)",
            "fr_FR": "Aucun service d'authentification (compte hors ligne)",
            "es_ES": "Sin servicio de autenticación (cuenta sin conexión)",
            "pt_BR": "Sem serviço de autenticação (conta offline)",
            "ru_RU": "Нет службы аутентификации (офлайн-аккаунт)",
            "tr_TR": "Kimlik doğrulama hizmeti yok (çevrimdışı hesap)",
            "pl_PL": "Brak usługi uwierzytelniania (konto offline)",
        },
        "No capes available": {
            "zh_CN": "没有可用的披风",
            "zh_TW": "沒有可用的披風",
            "ja_JP": "利用できるケープがありません",
            "ko_KR": "사용 가능한 망토가 없습니다",
            "de_DE": "Keine Umhänge verfügbar",
            "fr_FR": "Aucune cape disponible",
            "es_ES": "No hay capas disponibles",
            "pt_BR": "Nenhuma capa disponível",
            "ru_RU": "Доступных плащей нет",
            "tr_TR": "Kullanılabilir pelerin yok",
            "pl_PL": "Brak dostępnych peleryn",
        },
        "No launches recorded yet": {
            "zh_CN": "暂无启动记录",
            "zh_TW": "暫無啟動記錄",
            "ja_JP": "起動記録はまだありません",
            "ko_KR": "아직 실행 기록이 없습니다",
            "de_DE": "Noch keine Startvorgänge",
            "fr_FR": "Aucun lancement enregistré",
            "es_ES": "Aún no hay lanzamientos",
            "pt_BR": "Nenhum lançamento registrado",
            "ru_RU": "Запусков пока нет",
            "tr_TR": "Henüz başlatma kaydı yok",
            "pl_PL": "Brak zarejestrowanych uruchomień",
        },
        "Recent activity": {
            "zh_CN": "最近活动",
            "zh_TW": "最近活動",
            "ja_JP": "最近のアクティビティ",
            "ko_KR": "최근 활동",
            "de_DE": "Letzte Aktivität",
            "fr_FR": "Activité récente",
            "es_ES": "Actividad reciente",
            "pt_BR": "Atividade recente",
            "ru_RU": "Последняя активность",
            "tr_TR": "Son etkinlik",
            "pl_PL": "Ostatnia aktywność",
        },
        "Restart Minecraft after changing your skin to see it in game": {
            "zh_CN": "更换皮肤后，请重启 Minecraft 以便在游戏中看到新皮肤",
            "zh_TW": "更換皮膚後，請重啟 Minecraft 以便在遊戲中看到新皮膚",
            "ja_JP": "スキン変更後、ゲームに反映するには Minecraft を再起動してください",
            "ko_KR": "스킨을 변경한 후 게임에서 보려면 Minecraft를 다시 시작하세요",
            "de_DE": "Starte Minecraft nach dem Skinwechsel neu, um ihn im Spiel zu sehen",
            "fr_FR": "Redémarrez Minecraft après avoir changé de skin pour le voir en jeu",
            "es_ES": "Reinicia Minecraft tras cambiar tu skin para verla en el juego",
            "pt_BR": "Reinicie o Minecraft após trocar o skin para vê-lo no jogo",
            "ru_RU": "Перезапустите Minecraft после смены скина, чтобы увидеть его в игре",
            "tr_TR": "Skini değiştirdikten sonra oyunda görmek için Minecraft'ı yeniden başlatın",
            "pl_PL": "Uruchom ponownie Minecraft po zmianie skina, aby zobaczyć go w grze",
        },
        "Save my Minecraft character skin": {
            "zh_CN": "保存我的 Minecraft 角色皮肤",
            "zh_TW": "儲存我的 Minecraft 角色皮膚",
            "ja_JP": "Minecraft キャラクターのスキンを保存",
            "ko_KR": "내 Minecraft 캐릭터 스킨 저장",
            "de_DE": "Meinen Minecraft-Skin speichern",
            "fr_FR": "Enregistrer mon skin Minecraft",
            "es_ES": "Guardar mi skin de Minecraft",
            "pt_BR": "Salvar meu skin do Minecraft",
            "ru_RU": "Сохранить скин персонажа Minecraft",
            "tr_TR": "Minecraft karakter skinimi kaydet",
            "pl_PL": "Zapisz skina postaci Minecraft",
        },
        "Select cape": {
            "zh_CN": "选择披风",
            "zh_TW": "選擇披風",
            "ja_JP": "ケープを選択",
            "ko_KR": "망토 선택",
            "de_DE": "Umhang auswählen",
            "fr_FR": "Choisir la cape",
            "es_ES": "Elegir capa",
            "pt_BR": "Escolher capa",
            "ru_RU": "Выбрать плащ",
            "tr_TR": "Pelerin seç",
            "pl_PL": "Wybierz pelerynę",
        },
        "Set offline skin": {
            "zh_CN": "设置离线皮肤",
            "zh_TW": "設定離線皮膚",
            "ja_JP": "オフラインスキンを設定",
            "ko_KR": "오프라인 스킨 설정",
            "de_DE": "Offline-Skin festlegen",
            "fr_FR": "Définir un skin hors ligne",
            "es_ES": "Establecer skin sin conexión",
            "pt_BR": "Definir skin offline",
            "ru_RU": "Задать офлайн-скин",
            "tr_TR": "Çevrimdışı skin ayarla",
            "pl_PL": "Ustaw skin offline",
        },
        "Skin and cape": {
            "zh_CN": "皮肤与披风",
            "zh_TW": "皮膚與披風",
            "ja_JP": "スキンとケープ",
            "ko_KR": "스킨 및 망토",
            "de_DE": "Skin und Umhang",
            "fr_FR": "Skin et cape",
            "es_ES": "Skin y capa",
            "pt_BR": "Skin e capa",
            "ru_RU": "Скин и плащ",
            "tr_TR": "Skin ve pelerin",
            "pl_PL": "Skin i peleryna",
        },
        "{} (third-party Yggdrasil)": {
            "zh_CN": "{}（第三方 Yggdrasil）",
            "zh_TW": "{}（第三方 Yggdrasil）",
            "ja_JP": "{}（サードパーティ Yggdrasil）",
            "ko_KR": "{}(서드파티 Yggdrasil)",
            "de_DE": "{} (Drittanbieter-Yggdrasil)",
            "fr_FR": "{} (Yggdrasil tiers)",
            "es_ES": "{} (Yggdrasil de terceros)",
            "pt_BR": "{} (Yggdrasil de terceiros)",
            "ru_RU": "{} (сторонний Yggdrasil)",
            "tr_TR": "{} (üçüncü taraf Yggdrasil)",
            "pl_PL": "{} (Yggdrasil innej firmy)",
        },
        "{}月": {
            "en_US": "{}",
            "zh_CN": "{}月",
            "zh_TW": "{}月",
            "ja_JP": "{}月",
            "ko_KR": "{}월",
            "de_DE": "{}",
            "fr_FR": "{}",
            "es_ES": "{}",
            "pt_BR": "{}",
            "ru_RU": "{}",
            "tr_TR": "{}",
            "pl_PL": "{}",
        },
    },
    # The account details overlay's delete confirmation.
    "ConfirmDeleteAccount": {
        "Confirm delete": {
            "zh_CN": "确认删除",
            "zh_TW": "確認刪除",
            "ja_JP": "削除する",
            "ko_KR": "삭제 확인",
            "de_DE": "Löschen bestätigen",
            "fr_FR": "Confirmer la suppression",
            "es_ES": "Confirmar eliminación",
            "pt_BR": "Confirmar exclusão",
            "ru_RU": "Подтвердить удаление",
            "tr_TR": "Silmeyi onayla",
            "pl_PL": "Potwierdź usunięcie",
        },
        "Delete the account「{}」?": {
            "zh_CN": "是否确认删除档案「{}」？",
            "zh_TW": "是否確認刪除檔案「{}」？",
            "ja_JP": "アカウント「{}」を削除しますか？",
            "ko_KR": "계정 「{}」을(를) 삭제할까요?",
            "de_DE": "Konto「{}」löschen?",
            "fr_FR": "Supprimer le compte「{}」?",
            "es_ES": "¿Eliminar la cuenta「{}」?",
            "pt_BR": "Excluir a conta「{}」?",
            "ru_RU": "Удалить аккаунт「{}」?",
            "tr_TR": "「{}」hesabı silinsin mi?",
            "pl_PL": "Usunąć konto「{}」?",
        },
        "Wait a moment…": {
            "zh_CN": "稍等一下…",
            "zh_TW": "稍等一下…",
            "ja_JP": "少々お待ちください…",
            "ko_KR": "잠시만 기다려 주세요…",
            "de_DE": "Einen Moment…",
            "fr_FR": "Un instant…",
            "es_ES": "Un momento…",
            "pt_BR": "Um momento…",
            "ru_RU": "Подождите…",
            "tr_TR": "Bir saniye…",
            "pl_PL": "Chwileczkę…",
        },
        "The locally stored credentials will be removed. The account itself is not affected": {
            "zh_CN": "此操作将移除本地存储的帐户凭证，但不会影响该帐户本身",
            "zh_TW": "此操作將移除本地儲存的帳戶憑證，但不會影響該帳戶本身",
            "ja_JP": "ローカルに保存された資格情報を削除します。アカウント自体には影響しません",
            "ko_KR": "로컬에 저장된 자격 증명이 제거됩니다. 계정 자체에는 영향이 없습니다",
            "de_DE": "Die lokal gespeicherten Anmeldedaten werden entfernt. Das Konto selbst bleibt unberührt",
            "fr_FR": "Les identifiants stockés localement seront supprimés. Le compte lui-même n'est pas affecté",
            "es_ES": "Se eliminarán las credenciales guardadas localmente. La cuenta en sí no se ve afectada",
            "pt_BR": "As credenciais armazenadas localmente serão removidas. A conta em si não é afetada",
            "ru_RU": "Локально сохранённые учётные данные будут удалены. Сам аккаунт не затрагивается",
            "tr_TR": "Yerel olarak saklanan kimlik bilgileri kaldırılır. Hesabın kendisi etkilenmez",
            "pl_PL": "Lokalnie zapisane dane logowania zostaną usunięte. Samo konto nie zostanie zmienione",
        },
    },
    # The account switcher dropdown's "Add account" row.
    "DropdownOverlay": {
        "Add account": {
            "zh_CN": "添加账户",
            "zh_TW": "新增帳戶",
            "ja_JP": "アカウントを追加",
            "ko_KR": "계정 추가",
            "de_DE": "Konto hinzufügen",
            "fr_FR": "Ajouter un compte",
            "es_ES": "Añadir cuenta",
            "pt_BR": "Adicionar conta",
            "ru_RU": "Добавить аккаунт",
            "tr_TR": "Hesap ekle",
            "pl_PL": "Dodaj konto",
        },
    },
    # The crash report screen. There is no `en_US` row: an ASCII msgid is its
    # own English translation.
    "CrashView": {
        "Crash report": {
            "zh_CN": "崩溃报告",
            "zh_TW": "崩潰報告",
            "ja_JP": "クラッシュレポート",
            "ko_KR": "충돌 보고서",
            "de_DE": "Absturzbericht",
            "fr_FR": "Rapport de plantage",
            "es_ES": "Informe de bloqueo",
            "pt_BR": "Relatório de falha",
            "ru_RU": "Отчёт о сбое",
            "tr_TR": "Çökme raporu",
            "pl_PL": "Raport o awarii",
        },
        "Close": {
            "zh_CN": "关闭",
            "zh_TW": "關閉",
            "ja_JP": "閉じる",
            "ko_KR": "닫기",
            "de_DE": "Schließen",
            "fr_FR": "Fermer",
            "es_ES": "Cerrar",
            "pt_BR": "Fechar",
            "ru_RU": "Закрыть",
            "tr_TR": "Kapat",
            "pl_PL": "Zamknij",
        },
        "Suspicious keywords:": {
            "zh_CN": "可疑的关键词：",
            "zh_TW": "可疑的關鍵字：",
            "ja_JP": "疑わしいキーワード：",
            "ko_KR": "의심되는 키워드:",
            "de_DE": "Verdächtige Schlüsselwörter:",
            "fr_FR": "Mots-clés suspects :",
            "es_ES": "Palabras clave sospechosas:",
            "pt_BR": "Palavras-chave suspeitas:",
            "ru_RU": "Подозрительные ключевые слова:",
            "tr_TR": "Şüpheli anahtar kelimeler:",
            "pl_PL": "Podejrzane słowa kluczowe:",
        },
    },
    # The title bar's newspaper button, and the news overlay it opens.
    "TitleBar": {
        # The globe button left of the newspaper, which opens the multiplayer
        # dialog.
        "Multiplayer": {
            "zh_CN": "联机",
            "zh_TW": "多人連線",
            "ja_JP": "マルチプレイ",
            "ko_KR": "멀티플레이",
            "de_DE": "Mehrspieler",
            "fr_FR": "Multijoueur",
            "es_ES": "Multijugador",
            "pt_BR": "Multijogador",
            "ru_RU": "Сетевая игра",
            "tr_TR": "Çok oyunculu",
            "pl_PL": "Gra wieloosobowa",
        },
        "News": {
            "zh_CN": "新闻",
            "zh_TW": "新聞",
            "ja_JP": "ニュース",
            "ko_KR": "뉴스",
            "de_DE": "Neuigkeiten",
            "fr_FR": "Actualités",
            "es_ES": "Noticias",
            "pt_BR": "Notícias",
            "ru_RU": "Новости",
            "tr_TR": "Haberler",
            "pl_PL": "Nowości",
        },
    },
    "NewsListPanel": {
        "News": {
            "zh_CN": "新闻",
            "zh_TW": "新聞",
            "ja_JP": "ニュース",
            "ko_KR": "뉴스",
            "de_DE": "Neuigkeiten",
            "fr_FR": "Actualités",
            "es_ES": "Noticias",
            "pt_BR": "Notícias",
            "ru_RU": "Новости",
            "tr_TR": "Haberler",
            "pl_PL": "Nowości",
        },
        "Try adjusting the filters or search again": {
            "zh_CN": "尝试调整筛选条件或重新搜索",
            "zh_TW": "嘗試調整篩選條件或重新搜尋",
            "ja_JP": "フィルターを調整するか、もう一度検索してください",
            "ko_KR": "필터를 조정하거나 다시 검색해 보세요",
            "de_DE": "Passe die Filter an oder suche erneut",
            "fr_FR": "Essayez d'ajuster les filtres ou de rechercher à nouveau",
            "es_ES": "Prueba a ajustar los filtros o buscar de nuevo",
            "pt_BR": "Tente ajustar os filtros ou pesquisar novamente",
            "ru_RU": "Попробуйте изменить фильтры или выполнить поиск ещё раз",
            "tr_TR": "Filtreleri ayarlamayı veya yeniden aramayı deneyin",
            "pl_PL": "Spróbuj dostosować filtry lub wyszukać ponownie",
        },
    },
    # The hint on a Mojang news card, whose article opens in the browser.
    "NewsBannerCard": {
        "View in browser": {
            "zh_CN": "在浏览器中查看",
            "zh_TW": "在瀏覽器中檢視",
            "ja_JP": "ブラウザで開く",
            "ko_KR": "브라우저에서 열기",
            "de_DE": "Im Browser öffnen",
            "fr_FR": "Ouvrir dans le navigateur",
            "es_ES": "Abrir en el navegador",
            "pt_BR": "Abrir no navegador",
            "ru_RU": "Открыть в браузере",
            "tr_TR": "Tarayıcıda aç",
            "pl_PL": "Otwórz w przeglądarce",
        },
    },
    # The news browser's own resolved labels (see `NewsText` in
    # `globals/news.slint`).
    "NewsText": {
        "Type": {
            "zh_CN": "类型",
            "zh_TW": "類型",
            "ja_JP": "種類",
            "ko_KR": "종류",
            "de_DE": "Typ",
            "fr_FR": "Type",
            "es_ES": "Tipo",
            "pt_BR": "Tipo",
            "ru_RU": "Тип",
            "tr_TR": "Tür",
            "pl_PL": "Typ",
        },
        "Year": {
            "zh_CN": "年份",
            "zh_TW": "年份",
            "ja_JP": "年",
            "ko_KR": "연도",
            "de_DE": "Jahr",
            "fr_FR": "Année",
            "es_ES": "Año",
            "pt_BR": "Ano",
            "ru_RU": "Год",
            "tr_TR": "Yıl",
            "pl_PL": "Rok",
        },
        "Month": {
            "zh_CN": "月份",
            "zh_TW": "月份",
            "ja_JP": "月",
            "ko_KR": "월",
            "de_DE": "Monat",
            "fr_FR": "Mois",
            "es_ES": "Mes",
            "pt_BR": "Mês",
            "ru_RU": "Месяц",
            "tr_TR": "Ay",
            "pl_PL": "Miesiąc",
        },
        "Mojang news": {
            "zh_CN": "Mojang 新闻",
            "zh_TW": "Mojang 新聞",
            "ja_JP": "Mojang ニュース",
            "ko_KR": "Mojang 뉴스",
            "de_DE": "Mojang-Neuigkeiten",
            "fr_FR": "Actualités Mojang",
            "es_ES": "Noticias de Mojang",
            "pt_BR": "Notícias da Mojang",
            "ru_RU": "Новости Mojang",
            "tr_TR": "Mojang haberleri",
            "pl_PL": "Nowości Mojang",
        },
        "Java changelog": {
            "zh_CN": "Java 版更新日志",
            "zh_TW": "Java 版更新日誌",
            "ja_JP": "Java 版チェンジログ",
            "ko_KR": "Java 판 변경 로그",
            "de_DE": "Java-Changelog",
            "fr_FR": "Journal des modifications Java",
            "es_ES": "Registro de cambios de Java",
            "pt_BR": "Registro de alterações do Java",
            "ru_RU": "Журнал изменений Java",
            "tr_TR": "Java değişiklik günlüğü",
            "pl_PL": "Dziennik zmian Java",
        },
        "Release": {
            "zh_CN": "正式版",
            "zh_TW": "正式版",
            "ja_JP": "リリース",
            "ko_KR": "정식 버전",
            "de_DE": "Release",
            "fr_FR": "Version stable",
            "es_ES": "Versión estable",
            "pt_BR": "Versão estável",
            "ru_RU": "Релиз",
            "tr_TR": "Sürüm",
            "pl_PL": "Wydanie",
        },
        "Snapshot": {
            "zh_CN": "快照",
            "zh_TW": "快照",
            "ja_JP": "スナップショット",
            "ko_KR": "스냅샷",
            "de_DE": "Snapshot",
            "fr_FR": "Snapshot",
            "es_ES": "Snapshot",
            "pt_BR": "Snapshot",
            "ru_RU": "Снимок",
            "tr_TR": "Snapshot",
            "pl_PL": "Snapshot",
        },
        "Search news...": {
            "zh_CN": "搜索新闻...",
            "zh_TW": "搜尋新聞...",
            "ja_JP": "ニュースを検索...",
            "ko_KR": "뉴스 검색...",
            "de_DE": "Neuigkeiten durchsuchen...",
            "fr_FR": "Rechercher des actualités...",
            "es_ES": "Buscar noticias...",
            "pt_BR": "Pesquisar notícias...",
            "ru_RU": "Поиск новостей...",
            "tr_TR": "Haberlerde ara...",
            "pl_PL": "Szukaj nowości...",
        },
        "All": {
            "zh_CN": "全部",
            "zh_TW": "全部",
            "ja_JP": "すべて",
            "ko_KR": "전체",
            "de_DE": "Alle",
            "fr_FR": "Tous",
            "es_ES": "Todos",
            "pt_BR": "Todos",
            "ru_RU": "Все",
            "tr_TR": "Tümü",
            "pl_PL": "Wszystkie",
        },
        # The month chips' short names. The English msgid is the abbreviation
        # the month row shows in English; every other language names the month
        # its own way, CJK appending the unit ("1月", "1월") rather than a
        # separate word.
        "Jan": {
            "zh_CN": "1月",
            "zh_TW": "1月",
            "ja_JP": "1月",
            "ko_KR": "1월",
            "de_DE": "Jan",
            "fr_FR": "janv.",
            "es_ES": "ene",
            "pt_BR": "jan",
            "ru_RU": "янв",
            "tr_TR": "Oca",
            "pl_PL": "sty",
        },
        "Feb": {
            "zh_CN": "2月",
            "zh_TW": "2月",
            "ja_JP": "2月",
            "ko_KR": "2월",
            "de_DE": "Feb",
            "fr_FR": "févr.",
            "es_ES": "feb",
            "pt_BR": "fev",
            "ru_RU": "фев",
            "tr_TR": "Şub",
            "pl_PL": "lut",
        },
        "Mar": {
            "zh_CN": "3月",
            "zh_TW": "3月",
            "ja_JP": "3月",
            "ko_KR": "3월",
            "de_DE": "Mär",
            "fr_FR": "mars",
            "es_ES": "mar",
            "pt_BR": "mar",
            "ru_RU": "мар",
            "tr_TR": "Mar",
            "pl_PL": "mar",
        },
        "Apr": {
            "zh_CN": "4月",
            "zh_TW": "4月",
            "ja_JP": "4月",
            "ko_KR": "4월",
            "de_DE": "Apr",
            "fr_FR": "avr.",
            "es_ES": "abr",
            "pt_BR": "abr",
            "ru_RU": "апр",
            "tr_TR": "Nis",
            "pl_PL": "kwi",
        },
        "May": {
            "zh_CN": "5月",
            "zh_TW": "5月",
            "ja_JP": "5月",
            "ko_KR": "5월",
            "de_DE": "Mai",
            "fr_FR": "mai",
            "es_ES": "may",
            "pt_BR": "mai",
            "ru_RU": "май",
            "tr_TR": "May",
            "pl_PL": "maj",
        },
        "Jun": {
            "zh_CN": "6月",
            "zh_TW": "6月",
            "ja_JP": "6月",
            "ko_KR": "6월",
            "de_DE": "Jun",
            "fr_FR": "juin",
            "es_ES": "jun",
            "pt_BR": "jun",
            "ru_RU": "июн",
            "tr_TR": "Haz",
            "pl_PL": "cze",
        },
        "Jul": {
            "zh_CN": "7月",
            "zh_TW": "7月",
            "ja_JP": "7月",
            "ko_KR": "7월",
            "de_DE": "Jul",
            "fr_FR": "juil.",
            "es_ES": "jul",
            "pt_BR": "jul",
            "ru_RU": "июл",
            "tr_TR": "Tem",
            "pl_PL": "lip",
        },
        "Aug": {
            "zh_CN": "8月",
            "zh_TW": "8月",
            "ja_JP": "8月",
            "ko_KR": "8월",
            "de_DE": "Aug",
            "fr_FR": "août",
            "es_ES": "ago",
            "pt_BR": "ago",
            "ru_RU": "авг",
            "tr_TR": "Ağu",
            "pl_PL": "sie",
        },
        "Sep": {
            "zh_CN": "9月",
            "zh_TW": "9月",
            "ja_JP": "9月",
            "ko_KR": "9월",
            "de_DE": "Sep",
            "fr_FR": "sept.",
            "es_ES": "sep",
            "pt_BR": "set",
            "ru_RU": "сен",
            "tr_TR": "Eyl",
            "pl_PL": "wrz",
        },
        "Oct": {
            "zh_CN": "10月",
            "zh_TW": "10月",
            "ja_JP": "10月",
            "ko_KR": "10월",
            "de_DE": "Okt",
            "fr_FR": "oct.",
            "es_ES": "oct",
            "pt_BR": "out",
            "ru_RU": "окт",
            "tr_TR": "Eki",
            "pl_PL": "paź",
        },
        "Nov": {
            "zh_CN": "11月",
            "zh_TW": "11月",
            "ja_JP": "11月",
            "ko_KR": "11월",
            "de_DE": "Nov",
            "fr_FR": "nov.",
            "es_ES": "nov",
            "pt_BR": "nov",
            "ru_RU": "ноя",
            "tr_TR": "Kas",
            "pl_PL": "lis",
        },
        "Dec": {
            "zh_CN": "12月",
            "zh_TW": "12月",
            "ja_JP": "12月",
            "ko_KR": "12월",
            "de_DE": "Dez",
            "fr_FR": "déc.",
            "es_ES": "dic",
            "pt_BR": "dez",
            "ru_RU": "дек",
            "tr_TR": "Ara",
            "pl_PL": "gru",
        },
    },
    # The content browser's failure placeholder. The empty one was catalogued by
    # hand; this variant only exists when the remote search itself failed.
    "EmptyState": {
        "Search failed, please try again": {
            "zh_CN": "搜索失败，请检查网络连接",
            "zh_TW": "搜尋失敗，請檢查網路連線",
            "ja_JP": "検索に失敗しました。もう一度お試しください",
            "ko_KR": "검색에 실패했습니다. 다시 시도해 주세요",
            "de_DE": "Suche fehlgeschlagen, bitte erneut versuchen",
            "fr_FR": "Échec de la recherche, veuillez réessayer",
            "es_ES": "La búsqueda ha fallado, inténtalo de nuevo",
            "pt_BR": "A pesquisa falhou, tente novamente",
            "ru_RU": "Поиск не удался, попробуйте ещё раз",
            "tr_TR": "Arama başarısız oldu, lütfen tekrar deneyin",
            "pl_PL": "Wyszukiwanie nie powiodło się, spróbuj ponownie",
        },
        "Click here to retry": {
            "zh_CN": "点击此处重试",
            "zh_TW": "點擊此處重試",
            "ja_JP": "ここをクリックして再試行",
            "ko_KR": "여기를 클릭하여 다시 시도",
            "de_DE": "Hier klicken, um es erneut zu versuchen",
            "fr_FR": "Cliquez ici pour réessayer",
            "es_ES": "Haz clic aquí para reintentar",
            "pt_BR": "Clique aqui para tentar novamente",
            "ru_RU": "Нажмите здесь, чтобы повторить",
            "tr_TR": "Yeniden denemek için buraya tıklayın",
            "pl_PL": "Kliknij tutaj, aby spróbować ponownie",
        },
    },
    # The one game update reminder that replaced the two switches, and the three
    # choices it offers.
    "SettingsAccessibility": {
        "Game update reminder": {
            "zh_CN": "游戏更新提醒",
            "zh_TW": "遊戲更新提醒",
            "ja_JP": "ゲームの更新通知",
            "ko_KR": "게임 업데이트 알림",
            "de_DE": "Erinnerung an Spielupdates",
            "fr_FR": "Rappel des mises à jour du jeu",
            "es_ES": "Recordatorio de actualizaciones del juego",
            "pt_BR": "Lembrete de atualizações do jogo",
            "ru_RU": "Напоминание об обновлениях игры",
            "tr_TR": "Oyun güncellemesi hatırlatıcısı",
            "pl_PL": "Przypomnienie o aktualizacjach gry",
        },
        "Off": {
            "zh_CN": "关闭",
            "zh_TW": "關閉",
            "ja_JP": "オフ",
            "ko_KR": "끄기",
            "de_DE": "Aus",
            "fr_FR": "Désactivé",
            "es_ES": "Desactivado",
            "pt_BR": "Desativado",
            "ru_RU": "Выкл.",
            "tr_TR": "Kapalı",
            "pl_PL": "Wyłączone",
        },
        "Release": {
            "zh_CN": "正式版",
            "zh_TW": "正式版",
            "ja_JP": "正式版",
            "ko_KR": "정식 버전",
            "de_DE": "Release",
            "fr_FR": "Version finale",
            "es_ES": "Versión final",
            "pt_BR": "Versão final",
            "ru_RU": "Релиз",
            "tr_TR": "Sürüm",
            "pl_PL": "Wydanie",
        },
        "Release and snapshots": {
            "zh_CN": "正式版和快照版",
            "zh_TW": "正式版和快照版",
            "ja_JP": "正式版とスナップショット",
            "ko_KR": "정식 버전 및 스냅샷",
            "de_DE": "Release und Snapshots",
            "fr_FR": "Versions finales et snapshots",
            "es_ES": "Versiones finales e instantáneas",
            "pt_BR": "Versões finais e snapshots",
            "ru_RU": "Релизы и снапшоты",
            "tr_TR": "Sürümler ve anlık görüntüler",
            "pl_PL": "Wydania i snapshoty",
        },
    },
    # The notification centre's sentences. Their `{}` placeholders are filled
    # from the notice's args; the version, task and error ones were catalogued
    # by hand.
    "NotificationText": {
        "An update is ready to install. Click here to restart the launcher!": {
            "zh_CN": "已准备好安装更新，点击这里重启启动器！",
            "zh_TW": "已準備好安裝更新，點擊這裡重新啟動啟動器！",
            "ja_JP": "アップデートのインストール準備ができました。ここをクリックしてランチャーを再起動してください！",
            "ko_KR": "업데이트 설치 준비가 완료되었습니다. 여기를 클릭하여 런처를 다시 시작하세요!",
            "de_DE": "Ein Update kann jetzt installiert werden. Klicke hier, um den Launcher neu zu starten!",
            "fr_FR": "Une mise à jour est prête à être installée. Cliquez ici pour redémarrer le launcher !",
            "es_ES": "Una actualización está lista para instalarse. ¡Haz clic aquí para reiniciar el launcher!",
            "pt_BR": "Uma atualização está pronta para ser instalada. Clique aqui para reiniciar o launcher!",
            "ru_RU": "Обновление готово к установке. Нажмите здесь, чтобы перезапустить лаунчер!",
            "tr_TR": "Bir güncelleme yüklenmeye hazır. Başlatıcıyı yeniden başlatmak için buraya tıklayın!",
            "pl_PL": "Aktualizacja jest gotowa do zainstalowania. Kliknij tutaj, aby ponownie uruchomić launcher!",
        },
        "Game did not exit normally": {
            "zh_CN": "游戏未正常退出",
            "zh_TW": "遊戲未正常結束",
            "ja_JP": "ゲームが正常に終了しませんでした",
            "ko_KR": "게임이 정상적으로 종료되지 않았습니다",
            "de_DE": "Das Spiel wurde nicht ordnungsgemäß beendet",
            "fr_FR": "Le jeu ne s'est pas fermé correctement",
            "es_ES": "El juego no se cerró correctamente",
            "pt_BR": "O jogo não foi encerrado corretamente",
            "ru_RU": "Игра завершилась неправильно",
            "tr_TR": "Oyun düzgün kapanmadı",
            "pl_PL": "Gra nie zakończyła się prawidłowo",
        },
        "Minecraft {} has been released. Click here for details": {
            "zh_CN": "Minecraft {} 已发布，点击此处查看详细信息",
            "zh_TW": "Minecraft {} 已發布，點擊此處查看詳細資訊",
            "ja_JP": "Minecraft {} がリリースされました。ここをクリックして詳細を表示",
            "ko_KR": "Minecraft {}이(가) 출시되었습니다. 여기를 클릭하여 자세히 보기",
            "de_DE": "Minecraft {} wurde veröffentlicht. Klicke hier für Details",
            "fr_FR": "Minecraft {} est sorti. Cliquez ici pour plus de détails",
            "es_ES": "Minecraft {} se ha publicado. Haz clic aquí para ver los detalles",
            "pt_BR": "Minecraft {} foi lançado. Clique aqui para ver os detalhes",
            "ru_RU": "Minecraft {} вышел. Нажмите здесь, чтобы узнать подробности",
            "tr_TR": "Minecraft {} yayınlandı. Ayrıntılar için buraya tıklayın",
            "pl_PL": "Minecraft {} został wydany. Kliknij tutaj, aby zobaczyć szczegóły",
        },
        "{} seems to have crashed. Click here to view the crash report": {
            "zh_CN": "{} 似乎发生了崩溃，点击此处查看崩溃报告",
            "zh_TW": "{} 似乎發生了崩潰，點擊此處查看崩潰報告",
            "ja_JP": "{} がクラッシュしたようです。ここをクリックしてクラッシュレポートを表示",
            "ko_KR": "{}이(가) 충돌한 것 같습니다. 여기를 클릭하여 충돌 보고서 보기",
            "de_DE": "{} ist vermutlich abgestürzt. Klicke hier, um den Absturzbericht anzuzeigen",
            "fr_FR": "{} semble avoir planté. Cliquez ici pour afficher le rapport de plantage",
            "es_ES": "{} parece haberse bloqueado. Haz clic aquí para ver el informe de bloqueo",
            "pt_BR": "{} parece ter travado. Clique aqui para ver o relatório de falha",
            "ru_RU": "{}, похоже, завершилась сбоем. Нажмите здесь, чтобы открыть отчёт о сбое",
            "tr_TR": "{} çökmüş görünüyor. Çökme raporunu görüntülemek için buraya tıklayın",
            "pl_PL": "Wygląda na to, że {} uległa awarii. Kliknij tutaj, aby zobaczyć raport o awarii",
        },
        "{} downloaded. Click here to view": {
            "zh_CN": "{} 已下载。点击此处查看",
            "zh_TW": "{} 已下載。點擊此處查看",
            "ja_JP": "{} をダウンロードしました。ここをクリックして表示",
            "ko_KR": "{} 다운로드 완료. 여기를 클릭하여 보기",
            "de_DE": "{} wurde heruntergeladen. Klicke hier, um es anzuzeigen",
            "fr_FR": "{} a été téléchargé. Cliquez ici pour l'afficher",
            "es_ES": "{} se ha descargado. Haz clic aquí para verlo",
            "pt_BR": "{} foi baixado. Clique aqui para ver",
            "ru_RU": "{} загружено. Нажмите здесь, чтобы посмотреть",
            "tr_TR": "{} indirildi. Görüntülemek için buraya tıklayın",
            "pl_PL": "{} zostało pobrane. Kliknij tutaj, aby wyświetlić",
        },
        "{} installed. Click here to view": {
            "zh_CN": "{} 已安装。点击此处查看",
            "zh_TW": "{} 已安裝。點擊此處查看",
            "ja_JP": "{} をインストールしました。ここをクリックして表示",
            "ko_KR": "{} 설치 완료. 여기를 클릭하여 보기",
            "de_DE": "{} wurde installiert. Klicke hier, um es anzuzeigen",
            "fr_FR": "{} a été installé. Cliquez ici pour l'afficher",
            "es_ES": "{} se ha instalado. Haz clic aquí para verlo",
            "pt_BR": "{} foi instalado. Clique aqui para ver",
            "ru_RU": "{} установлено. Нажмите здесь, чтобы посмотреть",
            "tr_TR": "{} kuruldu. Görüntülemek için buraya tıklayın",
            "pl_PL": "{} zostało zainstalowane. Kliknij tutaj, aby wyświetlić",
        },
        "{} installed": {
            "zh_CN": "{} 已安装",
            "zh_TW": "{} 已安裝",
            "ja_JP": "{} をインストールしました",
            "ko_KR": "{} 설치 완료",
            "de_DE": "{} wurde installiert",
            "fr_FR": "{} a été installé",
            "es_ES": "{} se ha instalado",
            "pt_BR": "{} foi instalado",
            "ru_RU": "{} установлено",
            "tr_TR": "{} kuruldu",
            "pl_PL": "{} zostało zainstalowane",
        },
        "Click here to return to first-run setup": {
            "zh_CN": "点击这里回到首次启动设置",
            "zh_TW": "點擊這裡回到首次啟動設定",
            "ja_JP": "ここをクリックして初回セットアップに戻る",
            "ko_KR": "여기를 클릭하여 첫 실행 설정으로 돌아가기",
            "de_DE": "Klicke hier, um zur Ersteinrichtung zurückzukehren",
            "fr_FR": "Cliquez ici pour revenir à la configuration initiale",
            "es_ES": "Haz clic aquí para volver a la configuración inicial",
            "pt_BR": "Clique aqui para voltar à configuração inicial",
            "ru_RU": "Нажмите здесь, чтобы вернуться к первоначальной настройке",
            "tr_TR": "İlk kuruluma dönmek için buraya tıklayın",
            "pl_PL": "Kliknij tutaj, aby wrócić do konfiguracji początkowej",
        },
        "Conic Launcher has been updated to version {}.\n\nClick here to view the release notes!": {
            "zh_CN": "Conic Launcher 已更新到版本：{}。\n\n点击此处查看更新说明！",
            "zh_TW": "Conic Launcher 已更新至版本：{}。\n\n點擊此處查看更新說明！",
            "ja_JP": "Conic Launcher がバージョン {} に更新されました。\n\nリリースノートを見るにはここをクリックしてください！",
            "ko_KR": "Conic Launcher가 버전 {}(으)로 업데이트되었습니다.\n\n여기를 클릭하여 릴리스 노트를 확인하세요!",
            "de_DE": "Conic Launcher wurde auf Version {} aktualisiert.\n\nKlicke hier, um die Versionshinweise anzuzeigen!",
            "fr_FR": "Conic Launcher a été mis à jour vers la version {}.\n\nCliquez ici pour afficher les notes de version !",
            "es_ES": "Conic Launcher se ha actualizado a la versión {}.\n\n¡Haz clic aquí para ver las notas de la versión!",
            "pt_BR": "O Conic Launcher foi atualizado para a versão {}.\n\nClique aqui para ver as notas da versão!",
            "ru_RU": "Conic Launcher обновлён до версии {}.\n\nНажмите здесь, чтобы посмотреть примечания к выпуску!",
            "tr_TR": "Conic Launcher {} sürümüne güncellendi.\n\nSürüm notlarını görüntülemek için buraya tıklayın!",
            "pl_PL": "Conic Launcher został zaktualizowany do wersji {}.\n\nKliknij tutaj, aby zobaczyć informacje o wydaniu!",
        },
    },
    "ModInstall": {
        "Install this mod?": {
            "zh_CN": "要安装这个 Mod 吗？",
            "zh_TW": "要安裝這個 Mod 嗎？",
            "ja_JP": "このMODをインストールしますか？",
            "ko_KR": "이 모드를 설치할까요?",
            "de_DE": "Diesen Mod installieren?",
            "fr_FR": "Installer ce mod ?",
            "es_ES": "¿Instalar este mod?",
            "pt_BR": "Instalar este mod?",
            "ru_RU": "Установить этот мод?",
            "tr_TR": "Bu mod kurulsun mu?",
            "pl_PL": "Zainstalować ten mod?",
        },
        "Install these mods?": {
            "zh_CN": "要安装这些 Mod 吗？",
            "zh_TW": "要安裝這些 Mod 嗎？",
            "ja_JP": "これらのMODをインストールしますか？",
            "ko_KR": "이 모드들을 설치할까요?",
            "de_DE": "Diese Mods installieren?",
            "fr_FR": "Installer ces mods ?",
            "es_ES": "¿Instalar estos mods?",
            "pt_BR": "Instalar estes mods?",
            "ru_RU": "Установить эти моды?",
            "tr_TR": "Bu modlar kurulsun mu?",
            "pl_PL": "Zainstalować te mody?",
        },
        "Instance": {
            "zh_CN": "实例",
            "zh_TW": "實例",
            "ja_JP": "インスタンス",
            "ko_KR": "인스턴스",
            "de_DE": "Instanz",
            "fr_FR": "Instance",
            "es_ES": "Instancia",
            "pt_BR": "Instância",
            "ru_RU": "Экземпляр",
            "tr_TR": "Örnek",
            "pl_PL": "Instancja",
        },
        "The files are copied into this instance's mods folder.": {
            "zh_CN": "文件将被复制到该实例的 mods 文件夹。",
            "zh_TW": "檔案將被複製到該實例的 mods 資料夾。",
            "ja_JP": "ファイルはこのインスタンスの mods フォルダーにコピーされます。",
            "ko_KR": "파일이 이 인스턴스의 mods 폴더로 복사됩니다.",
            "de_DE": "Die Dateien werden in den mods-Ordner dieser Instanz kopiert.",
            "fr_FR": "Les fichiers sont copiés dans le dossier mods de cette instance.",
            "es_ES": "Los archivos se copian en la carpeta mods de esta instancia.",
            "pt_BR": "Os arquivos são copiados para a pasta mods desta instância.",
            "ru_RU": "Файлы будут скопированы в папку mods этого экземпляра.",
            "tr_TR": "Dosyalar bu örneğin mods klasörüne kopyalanır.",
            "pl_PL": "Pliki zostaną skopiowane do folderu mods tej instancji.",
        },
        "Cancel": {
            "zh_CN": "取消",
            "zh_TW": "取消",
            "ja_JP": "キャンセル",
            "ko_KR": "취소",
            "de_DE": "Abbrechen",
            "fr_FR": "Annuler",
            "es_ES": "Cancelar",
            "pt_BR": "Cancelar",
            "ru_RU": "Отмена",
            "tr_TR": "İptal",
            "pl_PL": "Anuluj",
        },
        "Install": {
            "zh_CN": "安装",
            "zh_TW": "安裝",
            "ja_JP": "インストール",
            "ko_KR": "설치",
            "de_DE": "Installieren",
            "fr_FR": "Installer",
            "es_ES": "Instalar",
            "pt_BR": "Instalar",
            "ru_RU": "Установить",
            "tr_TR": "Kur",
            "pl_PL": "Zainstaluj",
        },
    },
    "InstanceImport": {
        "Some modpack files cannot be downloaded automatically": {
            "zh_CN": "部分整合包文件无法自动下载",
            "zh_TW": "部分整合包檔案無法自動下載",
            "ja_JP": "一部のMODパックファイルを自動ダウンロードできません",
            "ko_KR": "일부 모드팩 파일을 자동으로 다운로드할 수 없습니다",
            "de_DE": "Einige Modpack-Dateien können nicht automatisch heruntergeladen werden",
            "fr_FR": "Certains fichiers du modpack ne peuvent pas être téléchargés automatiquement",
            "es_ES": "Algunos archivos del modpack no se pueden descargar automáticamente",
            "pt_BR": "Alguns arquivos do modpack não podem ser baixados automaticamente",
            "ru_RU": "Некоторые файлы модпака не удаётся скачать автоматически",
            "tr_TR": "Bazı mod paketi dosyaları otomatik olarak indirilemiyor",
            "pl_PL": "Niektórych plików modpacka nie można pobrać automatycznie",
        },
        "The pack lists files the launcher could not resolve. Continue without them, or cancel and download them manually.": {
            "zh_CN": "整合包列出了启动器无法解析的文件。你可以不带这些文件继续，或取消后手动下载。",
            "zh_TW": "整合包列出了啟動器無法解析的檔案。你可以不帶這些檔案繼續，或取消後手動下載。",
            "ja_JP": "MODパックに、ランチャーが解決できないファイルが含まれています。これらを含めずに続行するか、キャンセルして手動でダウンロードしてください。",
            "ko_KR": "모드팩에 런처가 확인할 수 없는 파일이 있습니다. 이 파일 없이 계속하거나 취소하고 직접 다운로드하세요.",
            "de_DE": "Das Modpack nennt Dateien, die der Launcher nicht auflösen konnte. Fahre ohne sie fort oder brich ab und lade sie manuell herunter.",
            "fr_FR": "Le modpack répertorie des fichiers que le lanceur n'a pas pu résoudre. Continuez sans eux ou annulez et téléchargez-les manuellement.",
            "es_ES": "El modpack incluye archivos que el launcher no pudo resolver. Continúa sin ellos o cancela y descárgalos manualmente.",
            "pt_BR": "O modpack lista arquivos que o launcher não conseguiu resolver. Continue sem eles ou cancele e baixe-os manualmente.",
            "ru_RU": "Модпак содержит файлы, которые лаунчер не смог определить. Продолжите без них или отмените и скачайте их вручную.",
            "tr_TR": "Mod paketi, başlatıcının çözümleyemediği dosyalar içeriyor. Bunlar olmadan devam edin veya iptal edip elle indirin.",
            "pl_PL": "Modpack zawiera pliki, których launcher nie mógł rozpoznać. Kontynuuj bez nich lub anuluj i pobierz je ręcznie.",
        },
        "Cancel": {
            "zh_CN": "取消",
            "zh_TW": "取消",
            "ja_JP": "キャンセル",
            "ko_KR": "취소",
            "de_DE": "Abbrechen",
            "fr_FR": "Annuler",
            "es_ES": "Cancelar",
            "pt_BR": "Cancelar",
            "ru_RU": "Отмена",
            "tr_TR": "İptal",
            "pl_PL": "Anuluj",
        },
        "Import this instance?": {
            "zh_CN": "要导入这个实例吗？",
            "zh_TW": "要匯入這個實例嗎？",
            "ja_JP": "このインスタンスをインポートしますか？",
            "ko_KR": "이 인스턴스를 가져올까요?",
            "de_DE": "Diese Instanz importieren?",
            "fr_FR": "Importer cette instance ?",
            "es_ES": "¿Importar esta instancia?",
            "pt_BR": "Importar esta instância?",
            "ru_RU": "Импортировать этот экземпляр?",
            "tr_TR": "Bu örnek içe aktarılsın mı?",
            "pl_PL": "Zaimportować tę instancję?",
        },
        "Import": {
            "zh_CN": "导入",
            "zh_TW": "匯入",
            "ja_JP": "インポート",
            "ko_KR": "가져오기",
            "de_DE": "Importieren",
            "fr_FR": "Importer",
            "es_ES": "Importar",
            "pt_BR": "Importar",
            "ru_RU": "Импортировать",
            "tr_TR": "İçe aktar",
            "pl_PL": "Importuj",
        },
        "Import anyway": {
            "zh_CN": "仍然导入",
            "zh_TW": "仍然匯入",
            "ja_JP": "それでもインポート",
            "ko_KR": "그래도 가져오기",
            "de_DE": "Trotzdem importieren",
            "fr_FR": "Importer quand même",
            "es_ES": "Importar de todos modos",
            "pt_BR": "Importar mesmo assim",
            "ru_RU": "Всё равно импортировать",
            "tr_TR": "Yine de içe aktar",
            "pl_PL": "Zaimportuj mimo to",
        },
        "Install this modpack?": {
            "zh_CN": "要安装这个整合包吗？",
            "zh_TW": "要安裝這個整合包嗎？",
            "ja_JP": "このMODパックをインストールしますか？",
            "ko_KR": "이 모드팩을 설치할까요?",
            "de_DE": "Dieses Modpack installieren?",
            "fr_FR": "Installer ce modpack ?",
            "es_ES": "¿Instalar este modpack?",
            "pt_BR": "Instalar este modpack?",
            "ru_RU": "Установить этот модпак?",
            "tr_TR": "Bu mod paketi kurulsun mu?",
            "pl_PL": "Zainstalować ten modpack?",
        },
        "Instance name": {
            "zh_CN": "实例名称",
            "zh_TW": "實例名稱",
            "ja_JP": "インスタンス名",
            "ko_KR": "인스턴스 이름",
            "de_DE": "Instanzname",
            "fr_FR": "Nom de l'instance",
            "es_ES": "Nombre de la instancia",
            "pt_BR": "Nome da instância",
            "ru_RU": "Имя экземпляра",
            "tr_TR": "Örnek adı",
            "pl_PL": "Nazwa instancji",
        },
        "Checking files": {
            "zh_CN": "正在检查文件",
            "zh_TW": "正在檢查檔案",
            "ja_JP": "ファイルを確認中",
            "ko_KR": "파일 확인 중",
            "de_DE": "Dateien werden geprüft",
            "fr_FR": "Vérification des fichiers",
            "es_ES": "Comprobando archivos",
            "pt_BR": "Verificando arquivos",
            "ru_RU": "Проверка файлов",
            "tr_TR": "Dosyalar kontrol ediliyor",
            "pl_PL": "Sprawdzanie plików",
        },
        "Install": {
            "zh_CN": "安装",
            "zh_TW": "安裝",
            "ja_JP": "インストール",
            "ko_KR": "설치",
            "de_DE": "Installieren",
            "fr_FR": "Installer",
            "es_ES": "Instalar",
            "pt_BR": "Instalar",
            "ru_RU": "Установить",
            "tr_TR": "Kur",
            "pl_PL": "Zainstaluj",
        },
        "Install anyway": {
            "zh_CN": "仍然安装",
            "zh_TW": "仍然安裝",
            "ja_JP": "それでもインストール",
            "ko_KR": "그래도 설치",
            "de_DE": "Trotzdem installieren",
            "fr_FR": "Installer quand même",
            "es_ES": "Instalar de todos modos",
            "pt_BR": "Instalar mesmo assim",
            "ru_RU": "Всё равно установить",
            "tr_TR": "Yine de kur",
            "pl_PL": "Zainstaluj mimo to",
        },
        "Could not check the modpack files": {
            "zh_CN": "无法检查整合包文件",
            "zh_TW": "無法檢查整合包檔案",
            "ja_JP": "MODパックのファイルを確認できませんでした",
            "ko_KR": "모드팩 파일을 확인할 수 없습니다",
            "de_DE": "Die Modpack-Dateien konnten nicht geprüft werden",
            "fr_FR": "Impossible de vérifier les fichiers du modpack",
            "es_ES": "No se pudieron comprobar los archivos del modpack",
            "pt_BR": "Não foi possível verificar os arquivos do modpack",
            "ru_RU": "Не удалось проверить файлы модпака",
            "tr_TR": "Mod paketi dosyaları kontrol edilemedi",
            "pl_PL": "Nie można sprawdzić plików modpacka",
        },
        "The modpack's file list could not be fetched. Check your connection, then retry.": {
            "zh_CN": "无法获取整合包的文件列表。请检查网络连接后重试。",
            "zh_TW": "無法取得整合包的檔案清單。請檢查網路連線後重試。",
            "ja_JP": "MODパックのファイル一覧を取得できませんでした。接続を確認してから再試行してください。",
            "ko_KR": "모드팩 파일 목록을 가져올 수 없습니다. 연결을 확인한 후 다시 시도하세요.",
            "de_DE": "Die Dateiliste des Modpacks konnte nicht geladen werden. Prüfe deine Verbindung und versuche es erneut.",
            "fr_FR": "La liste des fichiers du modpack n'a pas pu être récupérée. Vérifiez votre connexion, puis réessayez.",
            "es_ES": "No se pudo obtener la lista de archivos del modpack. Comprueba tu conexión y vuelve a intentarlo.",
            "pt_BR": "Não foi possível obter a lista de arquivos do modpack. Verifique sua conexão e tente novamente.",
            "ru_RU": "Не удалось получить список файлов модпака. Проверьте соединение и повторите попытку.",
            "tr_TR": "Mod paketinin dosya listesi alınamadı. Bağlantınızı kontrol edip yeniden deneyin.",
            "pl_PL": "Nie udało się pobrać listy plików modpacka. Sprawdź połączenie i spróbuj ponownie.",
        },
        "Retry": {
            "zh_CN": "重试",
            "zh_TW": "重試",
            "ja_JP": "再試行",
            "ko_KR": "다시 시도",
            "de_DE": "Erneut versuchen",
            "fr_FR": "Réessayer",
            "es_ES": "Reintentar",
            "pt_BR": "Tentar novamente",
            "ru_RU": "Повторить",
            "tr_TR": "Yeniden dene",
            "pl_PL": "Spróbuj ponownie",
        },
    },
    "LicensesDialog": {
        "Open source projects": {
            "zh_CN": "开源项目",
            "zh_TW": "開源專案",
            "ja_JP": "オープンソースプロジェクト",
            "ko_KR": "오픈 소스 프로젝트",
            "de_DE": "Open-Source-Projekte",
            "fr_FR": "Projets open source",
            "es_ES": "Proyectos de código abierto",
            "pt_BR": "Projetos de código aberto",
            "ru_RU": "Проекты с открытым исходным кодом",
            "tr_TR": "Açık kaynak projeler",
            "pl_PL": "Projekty open source",
        },
        # A crate whose manifest declares no `license` expression, only a
        # licence file.
        "License not declared": {
            "zh_CN": "未声明许可证",
            "zh_TW": "未宣告授權條款",
            "ja_JP": "ライセンスが未記載",
            "ko_KR": "라이선스 미표기",
            "de_DE": "Lizenz nicht angegeben",
            "fr_FR": "Licence non déclarée",
            "es_ES": "Licencia no declarada",
            "pt_BR": "Licença não declarada",
            "ru_RU": "Лицензия не указана",
            "tr_TR": "Lisans belirtilmemiş",
            "pl_PL": "Nie zadeklarowano licencji",
        },
    },
    # The remote lists' categories, fetched from the platforms: only the slugs
    # that are new to the tables, and the ones whose list renamed a key.
    "CategoryModsCurseforge": {
        "Addons": {
            "zh_CN": "附加组件",
            "zh_TW": "附加元件",
            "ja_JP": "アドオン",
            "ko_KR": "애드온",
            "de_DE": "Erweiterungen",
            "fr_FR": "Extensions",
            "es_ES": "Complementos",
            "pt_BR": "Complementos",
            "ru_RU": "Дополнения",
            "tr_TR": "Eklentiler",
            "pl_PL": "Dodatki",
        },
        "Creative Mode": {
            "zh_CN": "创造模式",
            "zh_TW": "創造模式",
            "ja_JP": "クリエイティブモード",
            "ko_KR": "크리에이티브 모드",
            "de_DE": "Kreativmodus",
            "fr_FR": "Mode créatif",
            "es_ES": "Modo creativo",
            "pt_BR": "Modo criativo",
            "ru_RU": "Творческий режим",
            "tr_TR": "Yaratıcı Mod",
            "pl_PL": "Tryb kreatywny",
        },
        "Education": {
            "zh_CN": "教育",
            "zh_TW": "教育",
            "ja_JP": "教育",
            "ko_KR": "교육",
            "de_DE": "Bildung",
            "fr_FR": "Éducation",
            "es_ES": "Educación",
            "pt_BR": "Educação",
            "ru_RU": "Обучение",
            "tr_TR": "Eğitim",
            "pl_PL": "Edukacja",
        },
        "Horror": {
            "zh_CN": "恐怖",
            "zh_TW": "恐怖",
            "ja_JP": "ホラー",
            "ko_KR": "공포",
            "de_DE": "Horror",
            "fr_FR": "Horreur",
            "es_ES": "Terror",
            "pt_BR": "Terror",
            "ru_RU": "Хоррор",
            "tr_TR": "Korku",
            "pl_PL": "Horror",
        },
    },
    "CategoryResourcepacksCurseforge": {
        "Data Packs": {
            "zh_CN": "数据包",
            "zh_TW": "資料包",
            "ja_JP": "データパック",
            "ko_KR": "데이터 팩",
            "de_DE": "Datenpakete",
            "fr_FR": "Packs de données",
            "es_ES": "Paquetes de datos",
            "pt_BR": "Pacotes de dados",
            "ru_RU": "Пакеты данных",
            "tr_TR": "Veri Paketleri",
            "pl_PL": "Pakiety danych",
        },
        "Font Packs": {
            "zh_CN": "字体包",
            "zh_TW": "字型包",
            "ja_JP": "フォントパック",
            "ko_KR": "글꼴 팩",
            "de_DE": "Schriftpakete",
            "fr_FR": "Packs de polices",
            "es_ES": "Paquetes de fuentes",
            "pt_BR": "Pacotes de fontes",
            "ru_RU": "Наборы шрифтов",
            "tr_TR": "Yazı Tipi Paketleri",
            "pl_PL": "Pakiety czcionek",
        },
        "Medieval": {
            "zh_CN": "中世纪",
            "zh_TW": "中世紀",
            "ja_JP": "中世",
            "ko_KR": "중세",
            "de_DE": "Mittelalter",
            "fr_FR": "Médiéval",
            "es_ES": "Medieval",
            "pt_BR": "Medieval",
            "ru_RU": "Средневековье",
            "tr_TR": "Orta Çağ",
            "pl_PL": "Średniowiecze",
        },
        "Miscellaneous": {
            "zh_CN": "杂项",
            "zh_TW": "雜項",
            "ja_JP": "その他",
            "ko_KR": "기타",
            "de_DE": "Sonstiges",
            "fr_FR": "Divers",
            "es_ES": "Varios",
            "pt_BR": "Diversos",
            "ru_RU": "Разное",
            "tr_TR": "Çeşitli",
            "pl_PL": "Różne",
        },
        "Steampunk": {
            "zh_CN": "蒸汽朋克",
            "zh_TW": "蒸氣龐克",
            "ja_JP": "スチームパンク",
            "ko_KR": "스팀펑크",
            "de_DE": "Steampunk",
            "fr_FR": "Steampunk",
            "es_ES": "Steampunk",
            "pt_BR": "Steampunk",
            "ru_RU": "Стимпанк",
            "tr_TR": "Steampunk",
            "pl_PL": "Steampunk",
        },
    },
    "CategoryResourcepacksModrinth": {
        "Combat": {
            "zh_CN": "战斗",
            "zh_TW": "戰鬥",
            "ja_JP": "戦闘",
            "ko_KR": "전투",
            "de_DE": "Kampf",
            "fr_FR": "Combat",
            "es_ES": "Combate",
            "pt_BR": "Combate",
            "ru_RU": "Бой",
            "tr_TR": "Savaş",
            "pl_PL": "Walka",
        },
        "Cursed": {
            "zh_CN": "诅咒",
            "zh_TW": "詛咒",
            "ja_JP": "呪い",
            "ko_KR": "저주",
            "de_DE": "Verflucht",
            "fr_FR": "Maudit",
            "es_ES": "Maldito",
            "pt_BR": "Amaldiçoado",
            "ru_RU": "Проклятое",
            "tr_TR": "Lanetli",
            "pl_PL": "Przeklęte",
        },
        "Decoration": {
            "zh_CN": "装饰",
            "zh_TW": "裝飾",
            "ja_JP": "装飾",
            "ko_KR": "장식",
            "de_DE": "Dekoration",
            "fr_FR": "Décoration",
            "es_ES": "Decoración",
            "pt_BR": "Decoração",
            "ru_RU": "Декор",
            "tr_TR": "Dekorasyon",
            "pl_PL": "Dekoracje",
        },
        "Modded": {
            "zh_CN": "模组",
            "zh_TW": "模組",
            "ja_JP": "モッド",
            "ko_KR": "모드",
            "de_DE": "Modifiziert",
            "fr_FR": "Moddé",
            "es_ES": "Modificado",
            "pt_BR": "Modificado",
            "ru_RU": "С модами",
            "tr_TR": "Modlu",
            "pl_PL": "Zmodyfikowane",
        },
        "Realistic": {
            "zh_CN": "写实",
            "zh_TW": "寫實",
            "ja_JP": "リアル",
            "ko_KR": "사실적",
            "de_DE": "Realistisch",
            "fr_FR": "Réaliste",
            "es_ES": "Realista",
            "pt_BR": "Realista",
            "ru_RU": "Реалистичное",
            "tr_TR": "Gerçekçi",
            "pl_PL": "Realistyczne",
        },
        "Simplistic": {
            "zh_CN": "简约",
            "zh_TW": "簡約",
            "ja_JP": "シンプル",
            "ko_KR": "단순",
            "de_DE": "Schlicht",
            "fr_FR": "Simpliste",
            "es_ES": "Sencillo",
            "pt_BR": "Simples",
            "ru_RU": "Простое",
            "tr_TR": "Sade",
            "pl_PL": "Proste",
        },
        "Tweaks": {
            "zh_CN": "微调",
            "zh_TW": "微調",
            "ja_JP": "調整",
            "ko_KR": "조정",
            "de_DE": "Anpassungen",
            "fr_FR": "Ajustements",
            "es_ES": "Ajustes",
            "pt_BR": "Ajustes",
            "ru_RU": "Твики",
            "tr_TR": "Ayarlar",
            "pl_PL": "Poprawki",
        },
        "Vanilla Like": {
            "zh_CN": "类似原版",
            "zh_TW": "類似原版",
            "ja_JP": "バニラ風",
            "ko_KR": "바닐라풍",
            "de_DE": "Vanilla-ähnlich",
            "fr_FR": "Style vanilla",
            "es_ES": "Estilo vanilla",
            "pt_BR": "Estilo vanilla",
            "ru_RU": "Похоже на ваниль",
            "tr_TR": "Vanilla Benzeri",
            "pl_PL": "Podobne do vanilla",
        },
    },
    "PanelFailure": {
        "Connection failed": {
            "zh_CN": "连接失败",
            "zh_TW": "連線失敗",
            "ja_JP": "接続に失敗しました",
            "ko_KR": "연결 실패",
            "de_DE": "Verbindung fehlgeschlagen",
            "fr_FR": "Échec de la connexion",
            "es_ES": "Error de conexión",
            "pt_BR": "Falha na conexão",
            "ru_RU": "Не удалось подключиться",
            "tr_TR": "Bağlantı başarısız",
            "pl_PL": "Połączenie nie powiodło się",
        },
        "Check your connection, then click here to retry": {
            "zh_CN": "请检查网络连接，然后点击此处重试",
            "zh_TW": "請檢查網路連線，然後點擊此處重試",
            "ja_JP": "接続を確認してから、ここをクリックして再試行してください",
            "ko_KR": "연결을 확인한 후 여기를 클릭해 다시 시도하세요",
            "de_DE": "Prüfe deine Verbindung und klicke dann hier, um es erneut zu versuchen",
            "fr_FR": "Vérifiez votre connexion, puis cliquez ici pour réessayer",
            "es_ES": "Comprueba tu conexión y haz clic aquí para reintentar",
            "pt_BR": "Verifique sua conexão e clique aqui para tentar novamente",
            "ru_RU": "Проверьте подключение и нажмите здесь, чтобы повторить",
            "tr_TR": "Bağlantını kontrol edip yeniden denemek için buraya tıkla",
            "pl_PL": "Sprawdź połączenie, a następnie kliknij tutaj, aby spróbować ponownie",
        },
    },
}

# The quick-join panel under the instance summary: one header, one toggle and
# the two empty states. The panel is the same on every platform, so the strings
# carry no platform-specific vocabulary.
SAVE_TAGS["QuickJoinPanel"] = {
    "Recent worlds": {
        "zh_CN": "最近游玩的存档",
        "zh_TW": "最近遊玩的存檔",
        "ja_JP": "最近プレイしたワールド",
        "ko_KR": "최근 플레이한 월드",
        "de_DE": "Zuletzt gespielte Welten",
        "fr_FR": "Mondes récents",
        "es_ES": "Mundos recientes",
        "pt_BR": "Mundos recentes",
        "ru_RU": "Недавние миры",
        "tr_TR": "Son oynanan dünyalar",
        "pl_PL": "Ostatnio grane światy",
    },
    "Recent servers": {
        "zh_CN": "最近游玩的服务器",
        "zh_TW": "最近遊玩的伺服器",
        "ja_JP": "最近プレイしたサーバー",
        "ko_KR": "최근 플레이한 서버",
        "de_DE": "Zuletzt gespielte Server",
        "fr_FR": "Serveurs récents",
        "es_ES": "Servidores recientes",
        "pt_BR": "Servidores recentes",
        "ru_RU": "Недавние серверы",
        "tr_TR": "Son oynanan sunucular",
        "pl_PL": "Ostatnio grane serwery",
    },
    "Quick join is not available for this version": {
        "zh_CN": "当前版本不支持快速加入",
        "zh_TW": "目前版本不支援快速加入",
        "ja_JP": "このバージョンではクイック参加を利用できません",
        "ko_KR": "이 버전에서는 빠른 참가를 사용할 수 없습니다",
        "de_DE": "Schnellbeitritt ist für diese Version nicht verfügbar",
        "fr_FR": "La connexion rapide n'est pas disponible pour cette version",
        "es_ES": "El acceso rápido no está disponible para esta versión",
        "pt_BR": "A entrada rápida não está disponível para esta versão",
        "ru_RU": "Быстрый вход недоступен в этой версии",
        "tr_TR": "Bu sürümde hızlı katılma kullanılamaz",
        "pl_PL": "Szybkie dołączanie nie jest dostępne w tej wersji",
    },
    "No servers yet": {
        "zh_CN": "还没有服务器",
        "zh_TW": "尚無伺服器",
        "ja_JP": "サーバーがまだありません",
        "ko_KR": "아직 서버가 없습니다",
        "de_DE": "Noch keine Server",
        "fr_FR": "Aucun serveur pour l'instant",
        "es_ES": "Aún no hay servidores",
        "pt_BR": "Nenhum servidor ainda",
        "ru_RU": "Серверов пока нет",
        "tr_TR": "Henüz sunucu yok",
        "pl_PL": "Brak serwerów",
    },
    "No worlds yet": {
        "zh_CN": "还没有存档",
        "zh_TW": "尚無存檔",
        "ja_JP": "ワールドがまだありません",
        "ko_KR": "아직 월드가 없습니다",
        "de_DE": "Noch keine Welten",
        "fr_FR": "Aucun monde pour l'instant",
        "es_ES": "Aún no hay mundos",
        "pt_BR": "Nenhum mundo ainda",
        "ru_RU": "Миров пока нет",
        "tr_TR": "Henüz dünya yok",
        "pl_PL": "Brak światów",
    },
}

# The crash reasons' labels live in a TSV: there are sixty-one of them, and a
# dict of twelve nested dicts per label would bury the rest of the table. The
# first column is the English msgid, the rest follow `LANGUAGES` without `en_US`.
CRASH_TEXT_TSV = Path(__file__).with_name("crash-i18n.tsv")
CRASH_LANGUAGES = LANGUAGES[:-1]
CRASH_TEXT: dict[str, dict[str, str]] = {}
for line in CRASH_TEXT_TSV.read_text(encoding="utf-8").splitlines():
    if not line or line.startswith("#"):
        continue
    msgid, *values = line.split("\t")
    if len(values) != len(CRASH_LANGUAGES):
        raise SystemExit(
            f"{CRASH_TEXT_TSV.name}: {msgid!r} has {len(values)} translations, "
            f"expected {len(CRASH_LANGUAGES)}"
        )
    CRASH_TEXT[msgid] = dict(zip(CRASH_LANGUAGES, values))
SAVE_TAGS["CrashText"] = CRASH_TEXT

# The task centre's cards and its stop confirmation.
# This update *replaces* the `TaskText` key of `SAVE_TAGS` above, so a new
# TaskText sentence belongs in the table below, not in the earlier one.
SAVE_TAGS.update({
    "TaskText": {
        "Downloading {}": {
            "zh_CN": "正在下载 {}",
            "zh_TW": "正在下載 {}",
            "ja_JP": "{} をダウンロード中",
            "ko_KR": "{} 다운로드 중",
            "de_DE": "{} wird heruntergeladen",
            "fr_FR": "Téléchargement de {}",
            "es_ES": "Descargando {}",
            "pt_BR": "Baixando {}",
            "ru_RU": "Загрузка {}",
            "tr_TR": "{} indiriliyor",
            "pl_PL": "Pobieranie {}",
        },
        "Installing {}": {
            "zh_CN": "正在安装 {}",
            "zh_TW": "正在安裝 {}",
            "ja_JP": "{} をインストール中",
            "ko_KR": "{} 설치 중",
            "de_DE": "{} wird installiert",
            "fr_FR": "Installation de {}",
            "es_ES": "Instalando {}",
            "pt_BR": "Instalando {}",
            "ru_RU": "Установка {}",
            "tr_TR": "{} kuruluyor",
            "pl_PL": "Instalowanie {}",
        },
        "Downloading Conic Nexus": {
            "zh_CN": "正在下载 Conic Nexus",
            "zh_TW": "正在下載 Conic Nexus",
            "ja_JP": "Conic Nexus をダウンロード中",
            "ko_KR": "Conic Nexus 다운로드 중",
            "de_DE": "Conic Nexus wird heruntergeladen",
            "fr_FR": "Téléchargement de Conic Nexus",
            "es_ES": "Descargando Conic Nexus",
            "pt_BR": "Baixando o Conic Nexus",
            "ru_RU": "Загрузка Conic Nexus",
            "tr_TR": "Conic Nexus indiriliyor",
            "pl_PL": "Pobieranie Conic Nexus",
        },
        "Preparing": {
            "zh_CN": "准备中",
            "zh_TW": "準備中",
            "ja_JP": "準備中",
            "ko_KR": "준비 중",
            "de_DE": "Wird vorbereitet",
            "fr_FR": "Préparation",
            "es_ES": "Preparando",
            "pt_BR": "Preparando",
            "ru_RU": "Подготовка",
            "tr_TR": "Hazırlanıyor",
            "pl_PL": "Przygotowywanie",
        },
        "Verifying files": {
            "zh_CN": "校验文件",
            "zh_TW": "驗證檔案",
            "ja_JP": "ファイルを検証中",
            "ko_KR": "파일 확인 중",
            "de_DE": "Dateien werden geprüft",
            "fr_FR": "Vérification des fichiers",
            "es_ES": "Verificando archivos",
            "pt_BR": "Verificando arquivos",
            "ru_RU": "Проверка файлов",
            "tr_TR": "Dosyalar doğrulanıyor",
            "pl_PL": "Sprawdzanie plików",
        },
        "Downloading": {
            "zh_CN": "下载中",
            "zh_TW": "下載中",
            "ja_JP": "ダウンロード中",
            "ko_KR": "다운로드 중",
            "de_DE": "Wird heruntergeladen",
            "fr_FR": "Téléchargement",
            "es_ES": "Descargando",
            "pt_BR": "Baixando",
            "ru_RU": "Загрузка",
            "tr_TR": "İndiriliyor",
            "pl_PL": "Pobieranie",
        },
        "Installing game": {
            "zh_CN": "安装游戏",
            "zh_TW": "安裝遊戲",
            "ja_JP": "ゲームをインストール中",
            "ko_KR": "게임 설치 중",
            "de_DE": "Spiel wird installiert",
            "fr_FR": "Installation du jeu",
            "es_ES": "Instalando el juego",
            "pt_BR": "Instalando o jogo",
            "ru_RU": "Установка игры",
            "tr_TR": "Oyun kuruluyor",
            "pl_PL": "Instalowanie gry",
        },
        "Installing Java": {
            "zh_CN": "安装 Java",
            "zh_TW": "安裝 Java",
            "ja_JP": "Java をインストール中",
            "ko_KR": "Java 설치 중",
            "de_DE": "Java wird installiert",
            "fr_FR": "Installation de Java",
            "es_ES": "Instalando Java",
            "pt_BR": "Instalando o Java",
            "ru_RU": "Установка Java",
            "tr_TR": "Java kuruluyor",
            "pl_PL": "Instalowanie Java",
        },
        "Installing mod loader": {
            "zh_CN": "安装模组加载器",
            "zh_TW": "安裝模組載入器",
            "ja_JP": "MODローダーをインストール中",
            "ko_KR": "모드 로더 설치 중",
            "de_DE": "Mod-Loader wird installiert",
            "fr_FR": "Installation du chargeur de mods",
            "es_ES": "Instalando el cargador de mods",
            "pt_BR": "Instalando o carregador de mods",
            "ru_RU": "Установка загрузчика модов",
            "tr_TR": "Mod yükleyici kuruluyor",
            "pl_PL": "Instalowanie loadera modów",
        },
        "Extracting files": {
            "zh_CN": "解压文件",
            "zh_TW": "解壓縮檔案",
            "ja_JP": "ファイルを展開中",
            "ko_KR": "파일 압축 해제 중",
            "de_DE": "Dateien werden entpackt",
            "fr_FR": "Extraction des fichiers",
            "es_ES": "Extrayendo archivos",
            "pt_BR": "Extraindo arquivos",
            "ru_RU": "Распаковка файлов",
            "tr_TR": "Dosyalar çıkarılıyor",
            "pl_PL": "Wypakowywanie plików",
        },
        "Finishing": {
            "zh_CN": "即将完成",
            "zh_TW": "即將完成",
            "ja_JP": "まもなく完了",
            "ko_KR": "마무리 중",
            "de_DE": "Wird abgeschlossen",
            "fr_FR": "Finalisation",
            "es_ES": "Finalizando",
            "pt_BR": "Finalizando",
            "ru_RU": "Завершение",
            "tr_TR": "Tamamlanıyor",
            "pl_PL": "Kończenie",
        },
        "Stopping…": {
            "zh_CN": "正在停止…",
            "zh_TW": "正在停止…",
            "ja_JP": "停止しています…",
            "ko_KR": "중지 중…",
            "de_DE": "Wird beendet…",
            "fr_FR": "Arrêt…",
            "es_ES": "Deteniendo…",
            "pt_BR": "Parando…",
            "ru_RU": "Остановка…",
            "tr_TR": "Durduruluyor…",
            "pl_PL": "Zatrzymywanie…",
        },
    },
    "CommandText": {
        "Open settings": {
            "zh_CN": "打开设置",
            "zh_TW": "開啟設定",
            "ja_JP": "設定を開く",
            "ko_KR": "설정 열기",
            "de_DE": "Einstellungen öffnen",
            "fr_FR": "Ouvrir les paramètres",
            "es_ES": "Abrir ajustes",
            "pt_BR": "Abrir configurações",
            "ru_RU": "Открыть настройки",
            "tr_TR": "Ayarları aç",
            "pl_PL": "Otwórz ustawienia",
        },
        "Open saves list": {
            "zh_CN": "打开存档列表",
            "zh_TW": "開啟存檔列表",
            "ja_JP": "ワールド一覧を開く",
            "ko_KR": "월드 목록 열기",
            "de_DE": "Weltenliste öffnen",
            "fr_FR": "Ouvrir la liste des sauvegardes",
            "es_ES": "Abrir lista de partidas guardadas",
            "pt_BR": "Abrir lista de mundos",
            "ru_RU": "Открыть список сохранений",
            "tr_TR": "Kayıt listesini aç",
            "pl_PL": "Otwórz listę światów",
        },
        "Open mods list": {
            "zh_CN": "打开模组列表",
            "zh_TW": "開啟模組列表",
            "ja_JP": "Mod一覧を開く",
            "ko_KR": "모드 목록 열기",
            "de_DE": "Mod-Liste öffnen",
            "fr_FR": "Ouvrir la liste des mods",
            "es_ES": "Abrir lista de mods",
            "pt_BR": "Abrir lista de mods",
            "ru_RU": "Открыть список модов",
            "tr_TR": "Mod listesini aç",
            "pl_PL": "Otwórz listę modów",
        },
        "Open resource packs list": {
            "zh_CN": "打开资源包列表",
            "zh_TW": "開啟資源包列表",
            "ja_JP": "リソースパック一覧を開く",
            "ko_KR": "리소스 팩 목록 열기",
            "de_DE": "Ressourcenpaketliste öffnen",
            "fr_FR": "Ouvrir la liste des packs de ressources",
            "es_ES": "Abrir lista de paquetes de recursos",
            "pt_BR": "Abrir lista de pacotes de recursos",
            "ru_RU": "Открыть список ресурспаков",
            "tr_TR": "Kaynak paketleri listesini aç",
            "pl_PL": "Otwórz listę paczek zasobów",
        },
        "Search actions…": {
            "zh_CN": "搜索操作…",
            "zh_TW": "搜尋操作…",
            "ja_JP": "操作を検索…",
            "ko_KR": "작업 검색…",
            "de_DE": "Aktionen durchsuchen…",
            "fr_FR": "Rechercher des actions…",
            "es_ES": "Buscar acciones…",
            "pt_BR": "Pesquisar ações…",
            "ru_RU": "Поиск действий…",
            "tr_TR": "İşlemlerde ara…",
            "pl_PL": "Szukaj działań…",
        },
    },
    "NotificationOverlay": {
        "Active tasks": {
            "zh_CN": "进行中的任务",
            "zh_TW": "進行中的任務",
            "ja_JP": "実行中のタスク",
            "ko_KR": "진행 중인 작업",
            "de_DE": "Laufende Aufgaben",
            "fr_FR": "Tâches en cours",
            "es_ES": "Tareas en curso",
            "pt_BR": "Tarefas em andamento",
            "ru_RU": "Активные задачи",
            "tr_TR": "Etkin görevler",
            "pl_PL": "Aktywne zadania",
        },
    },
    "ConfirmCancelTask": {
        "Stop the task「{}」?": {
            "zh_CN": "终止任务「{}」？",
            "zh_TW": "終止任務「{}」？",
            "ja_JP": "タスク「{}」を停止しますか？",
            "ko_KR": "작업「{}」을 중지할까요?",
            "de_DE": "Aufgabe „{}“ beenden?",
            "fr_FR": "Arrêter la tâche « {} » ?",
            "es_ES": "¿Detener la tarea «{}»?",
            "pt_BR": "Parar a tarefa «{}»?",
            "ru_RU": "Остановить задачу «{}»?",
            "tr_TR": "\"{}\" görevi durdurulsun mu?",
            "pl_PL": "Zatrzymać zadanie „{}”?",
        },
        "It has been running for a while. Stopping it may leave unfinished files or a half-created instance.": {
            "zh_CN": "任务已经运行了一段时间。终止后可能留下未完成的文件或半创建的实例。",
            "zh_TW": "任務已經執行了一段時間。終止後可能留下未完成的檔案或半建立的執行個體。",
            "ja_JP": "しばらく実行されています。停止すると、未完了のファイルや中途半端に作成されたインスタンスが残る可能性があります。",
            "ko_KR": "한동안 실행 중입니다. 중지하면 미완성 파일이나 일부만 생성된 인스턴스가 남을 수 있습니다.",
            "de_DE": "Die Aufgabe läuft bereits eine Weile. Beim Beenden können unfertige Dateien oder eine halb erstellte Instanz zurückbleiben.",
            "fr_FR": "Cette tâche s'exécute depuis un moment. L'arrêter peut laisser des fichiers inachevés ou une instance partiellement créée.",
            "es_ES": "La tarea lleva un tiempo en ejecución. Detenerla puede dejar archivos incompletos o una instancia a medio crear.",
            "pt_BR": "A tarefa está em execução há algum tempo. Pará-la pode deixar arquivos incompletos ou uma instância parcialmente criada.",
            "ru_RU": "Задача выполняется уже некоторое время. При остановке могут остаться незавершённые файлы или частично созданный экземпляр.",
            "tr_TR": "Görev bir süredir çalışıyor. Durdurmak, tamamlanmamış dosyalar veya yarım oluşturulmuş bir örnek bırakabilir.",
            "pl_PL": "Zadanie działa już od pewnego czasu. Zatrzymanie go może pozostawić nieukończone pliki lub częściowo utworzoną instancję.",
        },
        "Keep waiting": {
            "zh_CN": "继续等待",
            "zh_TW": "繼續等待",
            "ja_JP": "待機を続ける",
            "ko_KR": "계속 기다리기",
            "de_DE": "Weiter warten",
            "fr_FR": "Continuer d'attendre",
            "es_ES": "Seguir esperando",
            "pt_BR": "Continuar esperando",
            "ru_RU": "Продолжить ожидание",
            "tr_TR": "Beklemeye devam et",
            "pl_PL": "Czekaj dalej",
        },
        "Stop task": {
            "zh_CN": "终止任务",
            "zh_TW": "終止任務",
            "ja_JP": "タスクを停止",
            "ko_KR": "작업 중지",
            "de_DE": "Aufgabe beenden",
            "fr_FR": "Arrêter la tâche",
            "es_ES": "Detener tarea",
            "pt_BR": "Parar tarefa",
            "ru_RU": "Остановить задачу",
            "tr_TR": "Görevi durdur",
            "pl_PL": "Zatrzymaj zadanie",
        },
    },
})

# The empty state each remote list draws. The translations were already in every
# catalogue, under `RemoteListView`.
TRY_AGAIN = "Try adjusting keywords or filters and search again"


# The game view's launch button, the install strip beside it, the launch screen's
# wait and the instance settings' maintenance group.
SAVE_TAGS.update({
    # The launch page shows this while the task centre finishes whatever else it
    # is running; it is the same sentence the task cards use for a queued task.
    "LaunchView": {
        "Waiting for other tasks to finish": {
            "zh_CN": "等待其他任务完成",
            "zh_TW": "等待其他任務完成",
            "ja_JP": "他のタスクの完了を待っています",
            "ko_KR": "다른 작업이 완료되기를 기다리는 중",
            "de_DE": "Wartet auf andere Aufgaben",
            "fr_FR": "En attente d'autres tâches",
            "es_ES": "Esperando a que terminen otras tareas",
            "pt_BR": "Aguardando outras tarefas",
            "ru_RU": "Ожидание завершения других задач",
            "tr_TR": "Diğer görevlerin bitmesi bekleniyor",
            "pl_PL": "Oczekiwanie na zakończenie innych zadań",
        },
    },
    "InstanceSummary": {
        "Download": {
            "zh_CN": "下载",
            "zh_TW": "下載",
            "ja_JP": "ダウンロード",
            "ko_KR": "다운로드",
            "de_DE": "Herunterladen",
            "fr_FR": "Télécharger",
            "es_ES": "Descargar",
            "pt_BR": "Baixar",
            "ru_RU": "Скачать",
            "tr_TR": "İndir",
            "pl_PL": "Pobierz",
        },
        "Cancel": {
            "zh_CN": "取消",
            "zh_TW": "取消",
            "ja_JP": "キャンセル",
            "ko_KR": "취소",
            "de_DE": "Abbrechen",
            "fr_FR": "Annuler",
            "es_ES": "Cancelar",
            "pt_BR": "Cancelar",
            "ru_RU": "Отмена",
            "tr_TR": "İptal",
            "pl_PL": "Anuluj",
        },
        # The launch button while the instance's game process is alive.
        "Stop": {
            "zh_CN": "停止",
            "zh_TW": "停止",
            "ja_JP": "停止",
            "ko_KR": "중지",
            "de_DE": "Beenden",
            "fr_FR": "Arrêter",
            "es_ES": "Detener",
            "pt_BR": "Parar",
            "ru_RU": "Остановить",
            "tr_TR": "Durdur",
            "pl_PL": "Zatrzymaj",
        },
        # A task waiting for the exclusive lane, in the strip.
        "Waiting": {
            "zh_CN": "排队中",
            "zh_TW": "排隊中",
            "ja_JP": "待機中",
            "ko_KR": "대기 중",
            "de_DE": "Wartet",
            "fr_FR": "En attente",
            "es_ES": "En espera",
            "pt_BR": "Em espera",
            "ru_RU": "В очереди",
            "tr_TR": "Sırada",
            "pl_PL": "W kolejce",
        },
        # The three action icons beside the launch button carry no label, so
        # these hints are the only names they have. "Instance settings" repeats
        # the overlay's title because a hint is read on its own here.
        "Open instance folder": {
            "zh_CN": "打开实例文件夹",
            "zh_TW": "開啟實例資料夾",
            "ja_JP": "インスタンスのフォルダーを開く",
            "ko_KR": "인스턴스 폴더 열기",
            "de_DE": "Instanzordner öffnen",
            "fr_FR": "Ouvrir le dossier de l'instance",
            "es_ES": "Abrir la carpeta de la instancia",
            "pt_BR": "Abrir a pasta da instância",
            "ru_RU": "Открыть папку сборки",
            "tr_TR": "Örnek klasörünü aç",
            "pl_PL": "Otwórz folder instancji",
        },
        "Add to favorites": {
            "zh_CN": "添加到收藏夹",
            "zh_TW": "加入我的最愛",
            "ja_JP": "お気に入りに追加",
            "ko_KR": "즐겨찾기에 추가",
            "de_DE": "Zu Favoriten hinzufügen",
            "fr_FR": "Ajouter aux favoris",
            "es_ES": "Añadir a favoritos",
            "pt_BR": "Adicionar aos favoritos",
            "ru_RU": "Добавить в избранное",
            "tr_TR": "Favorilere ekle",
            "pl_PL": "Dodaj do ulubionych",
        },
        "Remove from favorites": {
            "zh_CN": "从收藏夹中移除",
            "zh_TW": "從我的最愛移除",
            "ja_JP": "お気に入りから削除",
            "ko_KR": "즐겨찾기에서 제거",
            "de_DE": "Aus Favoriten entfernen",
            "fr_FR": "Retirer des favoris",
            "es_ES": "Quitar de favoritos",
            "pt_BR": "Remover dos favoritos",
            "ru_RU": "Убрать из избранного",
            "tr_TR": "Favorilerden kaldır",
            "pl_PL": "Usuń z ulubionych",
        },
        "Instance settings": {
            "zh_CN": "实例设置",
            "zh_TW": "實例設定",
            "ja_JP": "インスタンス設定",
            "ko_KR": "인스턴스 설정",
            "de_DE": "Instanzeinstellungen",
            "fr_FR": "Paramètres de l'instance",
            "es_ES": "Ajustes de la instancia",
            "pt_BR": "Configurações da instância",
            "ru_RU": "Настройки сборки",
            "tr_TR": "Örnek ayarları",
            "pl_PL": "Ustawienia instancji",
        },
    },
    # The content detail panel's action pill and the hint on the heart beside it.
    # The pill owns its labels, which is why they are catalogued under `DetailPill`
    # rather than under the panel drawing it.
    "DetailPill": {
        "Download": {
            "zh_CN": "下载",
            "zh_TW": "下載",
            "ja_JP": "ダウンロード",
            "ko_KR": "다운로드",
            "de_DE": "Herunterladen",
            "fr_FR": "Télécharger",
            "es_ES": "Descargar",
            "pt_BR": "Baixar",
            "ru_RU": "Скачать",
            "tr_TR": "İndir",
            "pl_PL": "Pobierz",
        },
        "Cancel": {
            "zh_CN": "取消",
            "zh_TW": "取消",
            "ja_JP": "キャンセル",
            "ko_KR": "취소",
            "de_DE": "Abbrechen",
            "fr_FR": "Annuler",
            "es_ES": "Cancelar",
            "pt_BR": "Cancelar",
            "ru_RU": "Отмена",
            "tr_TR": "İptal",
            "pl_PL": "Anuluj",
        },
        # The resting face of an installed project, before its hover turns the
        # pill into a remove.
        "Downloaded": {
            "zh_CN": "已下载",
            "zh_TW": "已下載",
            "ja_JP": "ダウンロード済み",
            "ko_KR": "다운로드됨",
            "de_DE": "Heruntergeladen",
            "fr_FR": "Téléchargé",
            "es_ES": "Descargado",
            "pt_BR": "Baixado",
            "ru_RU": "Скачано",
            "tr_TR": "İndirildi",
            "pl_PL": "Pobrano",
        },
        "Remove": {
            "zh_CN": "删除",
            "zh_TW": "刪除",
            "ja_JP": "削除",
            "ko_KR": "삭제",
            "de_DE": "Entfernen",
            "fr_FR": "Supprimer",
            "es_ES": "Eliminar",
            "pt_BR": "Remover",
            "ru_RU": "Удалить",
            "tr_TR": "Kaldır",
            "pl_PL": "Usuń",
        },
    },
    "DetailBody": {
        "Add to favorites": {
            "zh_CN": "添加到收藏夹",
            "zh_TW": "加入我的最愛",
            "ja_JP": "お気に入りに追加",
            "ko_KR": "즐겨찾기에 추가",
            "de_DE": "Zu Favoriten hinzufügen",
            "fr_FR": "Ajouter aux favoris",
            "es_ES": "Añadir a favoritos",
            "pt_BR": "Adicionar aos favoritos",
            "ru_RU": "Добавить в избранное",
            "tr_TR": "Favorilere ekle",
            "pl_PL": "Dodaj do ulubionych",
        },
        "Remove from favorites": {
            "zh_CN": "从收藏夹中移除",
            "zh_TW": "從我的最愛移除",
            "ja_JP": "お気に入りから削除",
            "ko_KR": "즐겨찾기에서 제거",
            "de_DE": "Aus Favoriten entfernen",
            "fr_FR": "Retirer des favoris",
            "es_ES": "Quitar de favoritos",
            "pt_BR": "Remover dos favoritos",
            "ru_RU": "Убрать из избранного",
            "tr_TR": "Favorilerden kaldır",
            "pl_PL": "Usuń z ulubionych",
        },
    },
    "InstanceSettings": {
        # The instance background's dim slider, the same sentence and the same
        # translations as the global one in Settings → Appearance.
        "Background dim": {
            "zh_CN": "背景暗化",
            "zh_TW": "背景暗化",
            "ja_JP": "背景を暗く",
            "ko_KR": "배경 어둡게",
            "de_DE": "Hintergrund abdunkeln",
            "fr_FR": "Assombrissement de l'arrière-plan",
            "es_ES": "Oscurecimiento del fondo",
            "pt_BR": "Escurecimento do plano de fundo",
            "ru_RU": "Затемнение фона",
            "tr_TR": "Arka planı karartma",
            "pl_PL": "Przyciemnienie tła",
        },
        "Maintenance": {
            "zh_CN": "维护",
            "zh_TW": "維護",
            "ja_JP": "メンテナンス",
            "ko_KR": "유지 관리",
            "de_DE": "Wartung",
            "fr_FR": "Maintenance",
            "es_ES": "Mantenimiento",
            "pt_BR": "Manutenção",
            "ru_RU": "Обслуживание",
            "tr_TR": "Bakım",
            "pl_PL": "Konserwacja",
        },
        "View game logs": {
            "zh_CN": "查看游戏日志",
            "zh_TW": "檢視遊戲日誌",
            "ja_JP": "ゲームログを表示",
            "ko_KR": "게임 로그 보기",
            "de_DE": "Spiellogs anzeigen",
            "fr_FR": "Voir les journaux du jeu",
            "es_ES": "Ver registros del juego",
            "pt_BR": "Ver registros do jogo",
            "ru_RU": "Просмотреть логи игры",
            "tr_TR": "Oyun günlüklerini görüntüle",
            "pl_PL": "Zobacz dzienniki gry",
        },
        "Opens the instance's logs folder": {
            "zh_CN": "打开实例的日志文件夹",
            "zh_TW": "開啟實例的日誌資料夾",
            "ja_JP": "インスタンスのログフォルダーを開きます",
            "ko_KR": "인스턴스의 로그 폴더를 엽니다",
            "de_DE": "Öffnet den Log-Ordner der Instanz",
            "fr_FR": "Ouvre le dossier des journaux de l'instance",
            "es_ES": "Abre la carpeta de registros de la instancia",
            "pt_BR": "Abre a pasta de registros da instância",
            "ru_RU": "Открывает папку логов экземпляра",
            "tr_TR": "Örneğin günlük klasörünü açar",
            "pl_PL": "Otwiera folder dzienników instancji",
        },
        "Repair install": {
            "zh_CN": "修复安装",
            "zh_TW": "修復安裝",
            "ja_JP": "インストールを修復",
            "ko_KR": "설치 복구",
            "de_DE": "Installation reparieren",
            "fr_FR": "Réparer l'installation",
            "es_ES": "Reparar la instalación",
            "pt_BR": "Reparar a instalação",
            "ru_RU": "Восстановить установку",
            "tr_TR": "Kurulumu onar",
            "pl_PL": "Napraw instalację",
        },
        "Verifies and re-downloads the game files. It does not start the game": {
            "zh_CN": "校验并重新下载游戏文件，不会启动游戏",
            "zh_TW": "校驗並重新下載遊戲檔案，不會啟動遊戲",
            "ja_JP": "ゲームファイルを検証して再ダウンロードします。ゲームは起動しません",
            "ko_KR": "게임 파일을 검사하고 다시 다운로드합니다. 게임은 시작하지 않습니다",
            "de_DE": "Überprüft und lädt die Spieldateien erneut herunter. Das Spiel wird nicht gestartet",
            "fr_FR": "Vérifie et retélécharge les fichiers du jeu. Ne lance pas le jeu",
            "es_ES": "Verifica y vuelve a descargar los archivos del juego. No inicia el juego",
            "pt_BR": "Verifica e baixa novamente os arquivos do jogo. Não inicia o jogo",
            "ru_RU": "Проверяет и заново скачивает файлы игры. Игра не запускается",
            "tr_TR": "Oyun dosyalarını doğrular ve yeniden indirir. Oyunu başlatmaz",
            "pl_PL": "Weryfikuje i ponownie pobiera pliki gry. Nie uruchamia gry",
        },
    },
    "TaskText": {
        # A card whose task sits in the queue behind the exclusive lane.
        "Waiting for other tasks to finish": {
            "zh_CN": "等待其他任务完成",
            "zh_TW": "等待其他任務完成",
            "ja_JP": "他のタスクの完了を待っています",
            "ko_KR": "다른 작업이 완료되기를 기다리는 중",
            "de_DE": "Wartet auf andere Aufgaben",
            "fr_FR": "En attente d'autres tâches",
            "es_ES": "Esperando a que terminen otras tareas",
            "pt_BR": "Aguardando outras tarefas",
            "ru_RU": "Ожидание завершения других задач",
            "tr_TR": "Diğer görevlerin bitmesi bekleniyor",
            "pl_PL": "Oczekiwanie na zakończenie innych zadań",
        },
        "Importing {}": {
            "zh_CN": "正在导入 {}",
            "zh_TW": "正在匯入 {}",
            "ja_JP": "{} をインポート中",
            "ko_KR": "{} 가져오는 중",
            "de_DE": "{} wird importiert",
            "fr_FR": "Importation de {}",
            "es_ES": "Importando {}",
            "pt_BR": "Importando {}",
            "ru_RU": "Импорт {}",
            "tr_TR": "{} içe aktarılıyor",
            "pl_PL": "Importowanie {}",
        },
        "Copying files": {
            "zh_CN": "正在复制文件",
            "zh_TW": "正在複製檔案",
            "ja_JP": "ファイルをコピー中",
            "ko_KR": "파일 복사 중",
            "de_DE": "Dateien werden kopiert",
            "fr_FR": "Copie des fichiers",
            "es_ES": "Copiando archivos",
            "pt_BR": "Copiando arquivos",
            "ru_RU": "Копирование файлов",
            "tr_TR": "Dosyalar kopyalanıyor",
            "pl_PL": "Kopiowanie plików",
        },
    },
    # The warning before the launch button's Stop kills a live game.
    "ConfirmStopGame": {
        "Stop the running game?": {
            "zh_CN": "停止正在运行的游戏？",
            "zh_TW": "停止正在執行的遊戲？",
            "ja_JP": "実行中のゲームを停止しますか？",
            "ko_KR": "실행 중인 게임을 중지할까요?",
            "de_DE": "Laufendes Spiel beenden?",
            "fr_FR": "Arrêter le jeu en cours ?",
            "es_ES": "¿Detener el juego en ejecución?",
            "pt_BR": "Parar o jogo em execução?",
            "ru_RU": "Остановить запущенную игру?",
            "tr_TR": "Çalışan oyun durdurulsun mu?",
            "pl_PL": "Zatrzymać uruchomioną grę?",
        },
        "This may corrupt your game data. Only use it when Minecraft is stuck.": {
            "zh_CN": "这可能会导致你的游戏数据损坏，仅应在 Minecraft 异常卡死时使用。",
            "zh_TW": "這可能會導致你的遊戲資料損壞，僅應在 Minecraft 異常卡死時使用。",
            "ja_JP": "ゲームデータが破損する可能性があります。Minecraft が異常にフリーズした場合にのみ使用してください。",
            "ko_KR": "게임 데이터가 손상될 수 있습니다. Minecraft가 비정상적으로 멈춘 경우에만 사용하세요.",
            "de_DE": "Dies kann deine Spieldaten beschädigen. Nur verwenden, wenn Minecraft nicht mehr reagiert.",
            "fr_FR": "Cela peut corrompre les données de votre jeu. À utiliser uniquement si Minecraft est bloqué.",
            "es_ES": "Esto puede dañar los datos de tu juego. Úsalo solo cuando Minecraft se quede bloqueado.",
            "pt_BR": "Isso pode corromper os dados do seu jogo. Use apenas quando o Minecraft travar.",
            "ru_RU": "Это может повредить данные игры. Используйте только если Minecraft завис.",
            "tr_TR": "Bu, oyun verilerinize zarar verebilir. Yalnızca Minecraft takıldığında kullanın.",
            "pl_PL": "Może to uszkodzić dane gry. Używaj tylko wtedy, gdy Minecraft się zawiesi.",
        },
        "Keep playing": {
            "zh_CN": "继续游戏",
            "zh_TW": "繼續遊戲",
            "ja_JP": "ゲームを続ける",
            "ko_KR": "계속 플레이",
            "de_DE": "Weiterspielen",
            "fr_FR": "Continuer à jouer",
            "es_ES": "Seguir jugando",
            "pt_BR": "Continuar jogando",
            "ru_RU": "Продолжить игру",
            "tr_TR": "Oynamaya devam et",
            "pl_PL": "Kontynuuj grę",
        },
        "Stop game": {
            "zh_CN": "停止游戏",
            "zh_TW": "停止遊戲",
            "ja_JP": "ゲームを停止",
            "ko_KR": "게임 중지",
            "de_DE": "Spiel beenden",
            "fr_FR": "Arrêter le jeu",
            "es_ES": "Detener juego",
            "pt_BR": "Parar jogo",
            "ru_RU": "Остановить игру",
            "tr_TR": "Oyunu durdur",
            "pl_PL": "Zatrzymaj grę",
        },
    },
})

# The save details overlay: its title, the two captions its pills carry, and
# the notice drawn in place of the map for a save format it cannot read.
SAVE_TAGS.update({
    "SaveDetailsPanel": {
        "Save info": {
            "zh_CN": "存档信息",
            "zh_TW": "存檔資訊",
            "ja_JP": "ワールド情報",
            "ko_KR": "월드 정보",
            "de_DE": "Welt-Informationen",
            "fr_FR": "Informations sur la sauvegarde",
            "es_ES": "Información de la partida",
            "pt_BR": "Informações do mundo",
            "ru_RU": "О сохранении",
            "tr_TR": "Kayıt bilgisi",
            "pl_PL": "Informacje o świecie",
        },
        "Last played at": {
            "zh_CN": "最后游玩于",
            "zh_TW": "最後遊玩於",
            "ja_JP": "最終プレイ日時",
            "ko_KR": "마지막 플레이 일시",
            "de_DE": "Zuletzt gespielt am",
            "fr_FR": "Dernière partie le",
            "es_ES": "Última partida el",
            "pt_BR": "Última partida em",
            "ru_RU": "Последний запуск",
            "tr_TR": "Son oynanma tarihi",
            "pl_PL": "Ostatnio grano",
        },
        "Version": {
            "zh_CN": "版本",
            "zh_TW": "版本",
            "ja_JP": "バージョン",
            "ko_KR": "버전",
            "de_DE": "Version",
            "fr_FR": "Version",
            "es_ES": "Versión",
            "pt_BR": "Versão",
            "ru_RU": "Версия",
            "tr_TR": "Sürüm",
            "pl_PL": "Wersja",
        },
        "Map preview not supported": {
            "zh_CN": "地图预览暂不支持",
            "zh_TW": "地圖預覽暫不支援",
            "ja_JP": "マッププレビューは未対応です",
            "ko_KR": "지도 미리보기를 지원하지 않습니다",
            "de_DE": "Kartenvorschau nicht unterstützt",
            "fr_FR": "Aperçu de la carte non pris en charge",
            "es_ES": "Vista previa del mapa no compatible",
            "pt_BR": "Pré-visualização do mapa não compatível",
            "ru_RU": "Предпросмотр карты не поддерживается",
            "tr_TR": "Harita önizlemesi desteklenmiyor",
            "pl_PL": "Podgląd mapy nieobsługiwany",
        },
        "This world's format is not supported by the map preview.": {
            "zh_CN": "地图预览不支持该世界使用的存档格式。",
            "zh_TW": "地圖預覽不支援此世界使用的存檔格式。",
            "ja_JP": "このワールドの形式はマッププレビューでサポートされていません。",
            "ko_KR": "이 월드의 형식은 지도 미리보기에서 지원하지 않습니다.",
            "de_DE": "Das Format dieser Welt wird von der Kartenvorschau nicht unterstützt.",
            "fr_FR": "Le format de ce monde n'est pas pris en charge par l'aperçu de la carte.",
            "es_ES": "La vista previa del mapa no admite el formato de este mundo.",
            "pt_BR": "O formato deste mundo não é compatível com a pré-visualização do mapa.",
            "ru_RU": "Формат этого мира не поддерживается предпросмотром карты.",
            "tr_TR": "Bu dünyanın biçimi harita önizlemesi tarafından desteklenmiyor.",
            "pl_PL": "Format tego świata nie jest obsługiwany przez podgląd mapy.",
        },
    },
})

# The rows the settings trim renamed, and the one setting that replaced two. A
# new wording is a new msgid, so these are written here instead of being
# carried across; the entries they replace are in `DROP`.
# The sentence that explains a greyed-out auto-update switch on a
# package-manager install. It reads under the row only in that case, so it is
# still one entry, not a description on every install.
SAVE_TAGS["SettingsGeneral"].update({
    "Updates are provided by your package manager": {
        "zh_CN": "更新由包管理器提供",
        "zh_TW": "更新由套件管理員提供",
        "ja_JP": "アップデートはパッケージマネージャーから提供されます",
        "ko_KR": "업데이트는 패키지 관리자가 제공합니다",
        "de_DE": "Updates werden von deinem Paketmanager bereitgestellt",
        "fr_FR": "Les mises à jour sont fournies par votre gestionnaire de paquets",
        "es_ES": "Las actualizaciones las proporciona tu gestor de paquetes",
        "pt_BR": "As atualizações são fornecidas pelo seu gerenciador de pacotes",
        "ru_RU": "Обновления предоставляются вашим менеджером пакетов",
        "tr_TR": "Güncellemeler paket yöneticiniz tarafından sağlanır",
        "pl_PL": "Aktualizacje są dostarczane przez menedżer pakietów",
    },
})

SAVE_TAGS["SettingsGame"] = {
    "Game window size": {
        "zh_CN": "游戏窗口大小",
        "zh_TW": "遊戲視窗大小",
        "ja_JP": "ゲームウィンドウサイズ",
        "ko_KR": "게임 창 크기",
        "de_DE": "Fenstergröße im Spiel",
        "fr_FR": "Taille de la fenêtre de jeu",
        "es_ES": "Tamaño de la ventana del juego",
        "pt_BR": "Tamanho da janela do jogo",
        "ru_RU": "Размер окна игры",
        "tr_TR": "Oyun penceresi boyutu",
        "pl_PL": "Rozmiar okna gry",
    },
}

# The manual memory cap, which the launch settings and the instance settings
# both draw; the sentence is the same one under either context.
HEAP_SIZE = {
    "zh_CN": "手动指定 Java 堆的最大大小",
    "zh_TW": "手動指定 Java 堆積的最大大小",
    "ja_JP": "Javaヒープの最大サイズを手動で設定します",
    "ko_KR": "Java 최대 힙 크기를 직접 설정합니다",
    "de_DE": "Legt die maximale Java-Heap-Größe manuell fest",
    "fr_FR": "Définit manuellement la taille maximale du tas Java",
    "es_ES": "Define manualmente el tamaño máximo del heap de Java",
    "pt_BR": "Define manualmente o tamanho máximo do heap do Java",
    "ru_RU": "Задайте максимальный размер кучи Java вручную",
    "tr_TR": "Maksimum Java heap boyutunu elle ayarlayın",
    "pl_PL": "Ręcznie ustawia maksymalny rozmiar sterty Javy",
}

SAVE_TAGS["SettingsGame"].update(
    {"Manually set the maximum Java heap size": HEAP_SIZE}
)
SAVE_TAGS["InstanceSettings"].update(
    {"Manually set the maximum Java heap size": HEAP_SIZE}
)

SAVE_TAGS["SettingsJvm"] = {
    "Allow launching the game with these system Java runtimes": {
        "zh_CN": "允许使用系统中的这些 Java 环境启动游戏",
        "zh_TW": "允許使用系統中的這些 Java 環境啟動遊戲",
        "ja_JP": "システム上のこれらの Java ランタイムでのゲーム起動を許可する",
        "ko_KR": "시스템의 이 Java 환경으로 게임을 실행하도록 허용",
        "de_DE": "Spielstart mit diesen Java-Umgebungen des Systems erlauben",
        "fr_FR": "Autoriser le lancement du jeu avec ces environnements Java du système",
        "es_ES": "Permitir lanzar el juego con estos entornos Java del sistema",
        "pt_BR": "Permitir iniciar o jogo com estes ambientes Java do sistema",
        "ru_RU": "Разрешить запуск игры с этими средами Java из системы",
        "tr_TR": "Oyunu sistemdeki bu Java ortamlarıyla başlatmaya izin ver",
        "pl_PL": "Zezwól na uruchamianie gry z tymi środowiskami Java w systemie",
    },
}

SAVE_TAGS["SettingsDownload"] = {
    "Concurrent downloads": {
        "zh_CN": "并发下载",
        "zh_TW": "並發下載",
        "ja_JP": "同時ダウンロード",
        "ko_KR": "동시 다운로드",
        "de_DE": "Parallele Downloads",
        "fr_FR": "Téléchargements simultanés",
        "es_ES": "Descargas simultáneas",
        "pt_BR": "Downloads simultâneos",
        "ru_RU": "Параллельные загрузки",
        "tr_TR": "Eşzamanlı indirmeler",
        "pl_PL": "Równoczesne pobierania",
    },
    "Max download speed": {
        "zh_CN": "最大下载速度",
        "zh_TW": "最大下載速度",
        "ja_JP": "最大ダウンロード速度",
        "ko_KR": "최대 다운로드 속도",
        "de_DE": "Maximale Downloadgeschwindigkeit",
        "fr_FR": "Vitesse de téléchargement maximale",
        "es_ES": "Velocidad máxima de descarga",
        "pt_BR": "Velocidade máxima de download",
        "ru_RU": "Максимальная скорость загрузки",
        "tr_TR": "En fazla indirme hızı",
        "pl_PL": "Maksymalna prędkość pobierania",
    },
    "Unlimited": {
        "zh_CN": "不限速",
        "zh_TW": "不限速",
        "ja_JP": "無制限",
        "ko_KR": "무제한",
        "de_DE": "Unbegrenzt",
        "fr_FR": "Illimité",
        "es_ES": "Sin límite",
        "pt_BR": "Sem limite",
        "ru_RU": "Без ограничений",
        "tr_TR": "Sınırsız",
        "pl_PL": "Bez limitu",
    },
}

SAVE_TAGS["SettingsDownload"].update({
    "Max download speed": {
        "zh_CN": "最大下载速度",
        "zh_TW": "最大下載速度",
        "ja_JP": "最大ダウンロード速度",
        "ko_KR": "최대 다운로드 속도",
        "de_DE": "Maximale Downloadgeschwindigkeit",
        "fr_FR": "Vitesse de téléchargement maximale",
        "es_ES": "Velocidad máxima de descarga",
        "pt_BR": "Velocidade máxima de download",
        "ru_RU": "Максимальная скорость загрузки",
        "tr_TR": "En fazla indirme hızı",
        "pl_PL": "Maksymalna prędkość pobierania",
    },
})

SAVE_TAGS["SettingsAppearance"].update({
    "Background dim": {
        "zh_CN": "背景暗化",
        "zh_TW": "背景暗化",
        "ja_JP": "背景を暗く",
        "ko_KR": "배경 어둡게",
        "de_DE": "Hintergrund abdunkeln",
        "fr_FR": "Assombrissement de l'arrière-plan",
        "es_ES": "Oscurecimiento del fondo",
        "pt_BR": "Escurecimento do plano de fundo",
        "ru_RU": "Затемнение фона",
        "tr_TR": "Arka planı karartma",
        "pl_PL": "Przyciemnienie tła",
    },
})

SAVE_TAGS["SettingsAppearance"].update({
    "Background image follows mouse": {
        "zh_CN": "背景图像跟随鼠标移动",
        "zh_TW": "背景圖像跟隨滑鼠移動",
        "ja_JP": "背景画像がマウスに追従する",
        "ko_KR": "배경 이미지가 마우스를 따라감",
        "de_DE": "Hintergrundbild folgt der Maus",
        "fr_FR": "L'image de fond suit la souris",
        "es_ES": "La imagen de fondo sigue al ratón",
        "pt_BR": "A imagem de fundo segue o mouse",
        "ru_RU": "Фоновое изображение следует за мышью",
        "tr_TR": "Arka plan görseli fareyi izler",
        "pl_PL": "Obraz tła podąża za myszą",
    },
})

SAVE_TAGS["SettingsAudio"] = {
    "Show background music animation": {
        "zh_CN": "显示背景音乐动效",
        "zh_TW": "顯示背景音樂動效",
        "ja_JP": "背景音楽のアニメーションを表示する",
        "ko_KR": "배경 음악 애니메이션 표시",
        "de_DE": "Animation der Hintergrundmusik anzeigen",
        "fr_FR": "Afficher l'animation de la musique de fond",
        "es_ES": "Mostrar la animación de la música de fondo",
        "pt_BR": "Mostrar a animação da música de fundo",
        "ru_RU": "Показывать анимацию фоновой музыки",
        "tr_TR": "Arka plan müziği animasyonunu göster",
        "pl_PL": "Pokazuj animację muzyki w tle",
    },
}


# The account summary: the menu the title bar's account chip opens. Its card names
# the current account's kind, and the rows name every other stored account's, so
# the two label sets have to agree word for word.
SAVE_TAGS.update({
    "AccountSummary": {
        "Account details": {
            "zh_CN": "账户详情",
            "zh_TW": "帳戶詳情",
            "ja_JP": "アカウントの詳細",
            "ko_KR": "계정 세부정보",
            "de_DE": "Kontodetails",
            "fr_FR": "Détails du compte",
            "es_ES": "Detalles de la cuenta",
            "pt_BR": "Detalhes da conta",
            "ru_RU": "Данные аккаунта",
            "tr_TR": "Hesap ayrıntıları",
            "pl_PL": "Szczegóły konta",
        },
        "Add account": {
            "zh_CN": "添加账户",
            "zh_TW": "新增帳戶",
            "ja_JP": "アカウントを追加",
            "ko_KR": "계정 추가",
            "de_DE": "Konto hinzufügen",
            "fr_FR": "Ajouter un compte",
            "es_ES": "Añadir cuenta",
            "pt_BR": "Adicionar conta",
            "ru_RU": "Добавить аккаунт",
            "tr_TR": "Hesap ekle",
            "pl_PL": "Dodaj konto",
        },
        "Microsoft account": {
            "zh_CN": "Microsoft 账户",
            "zh_TW": "Microsoft 帳戶",
            "ja_JP": "Microsoft アカウント",
            "ko_KR": "Microsoft 계정",
            "de_DE": "Microsoft-Konto",
            "fr_FR": "Compte Microsoft",
            "es_ES": "Cuenta de Microsoft",
            "pt_BR": "Conta Microsoft",
            "ru_RU": "Аккаунт Microsoft",
            "tr_TR": "Microsoft hesabı",
            "pl_PL": "Konto Microsoft",
        },
        "Never refreshed": {
            "zh_CN": "尚未刷新",
            "zh_TW": "尚未重新整理",
            "ja_JP": "未更新",
            "ko_KR": "갱신된 적 없음",
            "de_DE": "Nie erneuert",
            "fr_FR": "Jamais actualisé",
            "es_ES": "Nunca actualizado",
            "pt_BR": "Nunca atualizado",
            "ru_RU": "Не обновлялось",
            "tr_TR": "Hiç yenilenmedi",
            "pl_PL": "Nigdy nie odświeżono",
        },
        "Offline account": {
            "zh_CN": "离线账户",
            "zh_TW": "離線帳戶",
            "ja_JP": "オフラインアカウント",
            "ko_KR": "오프라인 계정",
            "de_DE": "Offline-Konto",
            "fr_FR": "Compte hors ligne",
            "es_ES": "Cuenta sin conexión",
            "pt_BR": "Conta offline",
            "ru_RU": "Офлайн-аккаунт",
            "tr_TR": "Çevrimdışı hesap",
            "pl_PL": "Konto offline",
        },
        "Other accounts": {
            "zh_CN": "其他账户",
            "zh_TW": "其他帳戶",
            "ja_JP": "他のアカウント",
            "ko_KR": "다른 계정",
            "de_DE": "Weitere Konten",
            "fr_FR": "Autres comptes",
            "es_ES": "Otras cuentas",
            "pt_BR": "Outras contas",
            "ru_RU": "Другие аккаунты",
            "tr_TR": "Diğer hesaplar",
            "pl_PL": "Inne konta",
        },
        "Refreshed {}": {
            "zh_CN": "已于 {} 刷新",
            "zh_TW": "已於 {} 重新整理",
            "ja_JP": "{} に更新",
            "ko_KR": "{}에 갱신됨",
            "de_DE": "Erneuert am {}",
            "fr_FR": "Actualisé le {}",
            "es_ES": "Actualizado el {}",
            "pt_BR": "Atualizado em {}",
            "ru_RU": "Обновлено {}",
            "tr_TR": "{} tarihinde yenilendi",
            "pl_PL": "Odświeżono {}",
        },
        "Yggdrasil account": {
            "zh_CN": "Yggdrasil 账户",
            "zh_TW": "Yggdrasil 帳戶",
            "ja_JP": "Yggdrasil アカウント",
            "ko_KR": "Yggdrasil 계정",
            "de_DE": "Yggdrasil-Konto",
            "fr_FR": "Compte Yggdrasil",
            "es_ES": "Cuenta de Yggdrasil",
            "pt_BR": "Conta Yggdrasil",
            "ru_RU": "Аккаунт Yggdrasil",
            "tr_TR": "Yggdrasil hesabı",
            "pl_PL": "Konto Yggdrasil",
        },
    },
})


def unescape(text: str) -> str:
    escapes = {'"': '"', "\\": "\\", "n": "\n"}
    return re.sub(r"\\(.)", lambda found: escapes.get(found.group(1), found.group(0)), text)


def escape(text: str) -> str:
    return text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")


# The iced frontend's translation call sites: `t("Context", "Sentence")` and
# `t_args("Context", "Sentence", …)`, whose first two arguments are the pair a
# `.slint` file's `@tr("Context" => "Sentence")` became. A method call
# (`shared.i18n.t(…)`) matches as well — the name is all that is looked for — and
# so does one rustfmt broke over several lines, since the pattern spans the
# newline. A call in a doc comment would match too, which is why comment lines are
# dropped before the scan rather than after it.
CALL_SITE = re.compile(
    r'\btr?(?:_args)?\s*\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"'
)


def iced_call_sites() -> set[tuple[str, str]]:
    """Every `(context, msgid)` pair the iced frontend asks a catalogue for.

    Nothing else is filtered: a call in a test asks for the same pair as the one
    in the code it covers, and the set drops the duplicate.
    """
    pairs: set[tuple[str, str]] = set()

    for path in sorted(ICED.rglob("*.rs")):
        source = path.read_text(encoding="utf-8")
        # A test asks for sentences the catalogues deliberately do not carry —
        # that is how the fallback is checked — so the scan stops at the file's
        # test module, which the tree keeps last, rather than reporting them.
        source = source.split("#[cfg(test)]")[0]
        # Comment lines are blanked rather than dropped, so the line numbers the
        # scan sees are the file's own if this ever has to be reported.
        source = "\n".join(
            "" if line.lstrip().startswith("//") else line
            for line in source.split("\n")
        )
        for found in CALL_SITE.finditer(source):
            pairs.add((unescape(found.group(1)), unescape(found.group(2))))

    return pairs


def hardcoded_strings(pairs: set[tuple[str, str]], catalogues: list[Path]) -> int:
    """Count the catalogue's sentences the frontend spells out instead of asking for.

    A ported component that writes `text("Sign in")` where the `.slint` wrote
    `@tr("AccountAdd" => "Sign in")` translates into nothing: the catalogue carries
    the sentence, the call site never asks for it, and every language reads the
    source string. The check above cannot see that — it only looks at calls that
    exist — so this counts the ones that do not, which is the number that has to
    fall for the port to be translated at all.
    """
    wanted: set[str] = set()

    for path in catalogues:
        for _context, msgid, _msgstr in parse_po(path)[0]:
            if msgid:
                wanted.add(msgid)

    # A region marked `i18n-keys` holds lookup keys rather than text a `view`
    # draws: the table's words are the catalogue's own, resolved by a function that
    # reads the table, so they are translated without a call site that says so.
    def without_keys(path: Path) -> str:
        body = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        kept, skipping = [], False
        for line in body.split("\n"):
            if "i18n-keys-begin" in line:
                skipping = True
            # A doc comment quotes the `.slint`'s own `@tr("…")` to say which
            # sentence it ported; that is a note about the sentence, not a copy of
            # it that a view draws.
            if not skipping and not line.lstrip().startswith("//"):
                kept.append(line)
            if "i18n-keys-end" in line:
                skipping = False

        return "\n".join(kept)

    sources = "\n".join(without_keys(path) for path in sorted(ICED.rglob("*.rs")))

    # A sentence some call site does ask for is translated where it matters, even
    # if the same words are also spelled out elsewhere.
    asked = {msgid for _context, msgid in pairs}

    return sum(
        1
        for msgid in wanted
        if msgid not in asked and f'"{msgid}"' in sources
    )


def parse_po(path: Path) -> tuple[list[tuple[str | None, str, str]], str]:
    """Reads a catalogue into an ordered list of `(context, msgid, msgstr)` and
    the header that preceded them.

    The header comes back as the raw text it was written as. It is a `msgid ""`
    whose `msgstr` is a multi-line blob of `\n`-terminated metadata, and
    round-tripping it through the parser would re-escape the escapes — so it is
    sliced out and handed back untouched.
    """
    text = path.read_text(encoding="utf-8")
    entries: list[tuple[str | None, str, str]] = []
    ctx = msgid = msgstr = None
    field = None
    for raw in text.split("\n"):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        # The parentheses matter: `x := a and b` binds `x` to the whole `and`,
        # so an unwrapped walrus here would make `match` the `field` string on
        # the iterations where `field` is falsy.
        if (found := re.fullmatch(r'msgctxt\s+"(.*)"', line)) is not None:
            if msgid:
                entries.append((ctx, msgid, msgstr or ""))
                ctx = msgid = msgstr = None
            ctx, field = unescape(found.group(1)), "ctx"
        elif (found := re.fullmatch(r'msgid\s+"(.*)"', line)) is not None:
            if field == "str" and msgid:
                entries.append((ctx, msgid, msgstr or ""))
                ctx = msgid = msgstr = None
            msgid, field = unescape(found.group(1)), "id"
        elif (found := re.fullmatch(r'msgstr\s+"(.*)"', line)) is not None:
            msgstr, field = unescape(found.group(1)), "str"
        elif field and (found := re.fullmatch(r'"(.*)"', line)) is not None:
            if field == "ctx":
                ctx += unescape(found.group(1))
            elif field == "id":
                msgid += unescape(found.group(1))
            else:
                msgstr += unescape(found.group(1))
    if msgid:
        entries.append((ctx, msgid, msgstr or ""))
    return entries, header_block(text)


def header_block(text: str) -> str:
    """The comment lines and the `msgid ""` entry, verbatim and without the blank
    line that follows it."""
    lines = text.split("\n")
    start = next(
        (index for index, line in enumerate(lines) if line.startswith("msgid \"\"")), None
    )
    if start is None:
        return ""
    # Back up over the `#` comments that introduce the catalogue.
    while start > 0 and lines[start - 1].startswith("#"):
        start -= 1
    end = start
    while end < len(lines) and not (
        lines[end].startswith("msgctxt ") or lines[end].startswith("#: ")
    ):
        end += 1
    return "\n".join(lines[start:end]).rstrip()


def render(header: str, entries: list[tuple[str | None, str, str]]) -> str:
    out = [header, ""]
    for ctx, msgid, msgstr in entries:
        out.append("#: ui")
        if ctx is not None:
            out.append(f'msgctxt "{escape(ctx)}"')
        out.append(f'msgid "{escape(msgid)}"')
        out.append(f'msgstr "{escape(msgstr)}"')
        out.append("")
    return "\n".join(out)


def main() -> int:
    wanted: set[tuple[str | None, str]] = set()
    if len(sys.argv) > 1:
        pot, _ = parse_po(Path(sys.argv[1]))
        wanted |= {(ctx, msgid) for ctx, msgid, _ in pot if msgid}
    else:
        print("no .pot given: the wanted pairs are the iced call sites' alone")

    calls = iced_call_sites()
    print(f"iced call sites: {len(calls)}")
    wanted |= calls

    untranslated: list[tuple[str, str, str]] = []
    # A pair the iced frontend asks for that no catalogue ends up with reads as
    # English in every language, and nothing at runtime says so.
    unanswered: set[tuple[str, str]] = set()

    for language in LANGUAGES:
        path = I18N / language / "LC_MESSAGES" / f"{DOMAIN}.po"
        entries, header = parse_po(path)
        by_key = {(ctx, msgid): msgstr for ctx, msgid, msgstr in entries}

        # Drop what no longer has a component, re-key what moved, add what is new.
        result: list[tuple[str | None, str, str]] = []
        for ctx, msgid, msgstr in entries:
            if (ctx, msgid) in DROP:
                continue
            if ctx in CONTEXT_RENAME:
                result.append((CONTEXT_RENAME[ctx], msgid, msgstr))
                continue
            if (ctx, msgid) in RECONTEXT:
                for target in RECONTEXT[(ctx, msgid)]:
                    result.append((target, msgid, msgstr))
                continue
            result.append((ctx, msgid, msgstr))

        present = {(ctx, msgid) for ctx, msgid, _ in result}
        additions: list[tuple[str | None, str, str]] = []
        for context, sentences in SAVE_TAGS.items():
            for msgid, translations in sentences.items():
                key = (context, msgid)
                if key in present:
                    continue
                if key not in wanted:
                    print(f"  skipping {key!r}: not in the .pot")
                    continue
                # The table is asked first, because an ASCII msgid *is* its own
                # English translation and so carries no `en_US` row, while a
                # Chinese one is only the source language and does carry one.
                value = translations.get(language)
                if value is None and language == "en_US":
                    # `en_US` is the fallback: the msgid is the English source.
                    value = msgid
                if value is None and language == "zh_CN" and not msgid.isascii():
                    # The Chinese msgids are the source language — those dialogs
                    # were never internationalized — so there is nothing to look
                    # up for `zh_CN` and the source is the right answer.
                    value = msgid
                if value is None:
                    untranslated.append((language, context, msgid))
                    continue
                additions.append((context, msgid, value))
        # `zh_CN` is the source language of the Chinese msgids.
        for context, msgid, _ in list(additions):
            if msgid == msgid and language == "zh_CN" and (context, msgid) not in wanted:
                pass
        present |= {(ctx, msgid) for ctx, msgid, _ in additions}

        # The remote lists' empty state, re-keyed above from `RemoteListView`.
        for panel in ("ContentModsPanel", "ContentResourcepacksPanel", "ContentPacksPanel"):
            key = (panel, TRY_AGAIN)
            if key in present or key not in wanted:
                continue
            source = by_key.get(("RemoteListView", TRY_AGAIN), TRY_AGAIN)
            additions.append((panel, TRY_AGAIN, source))
        present |= {(ctx, msgid) for ctx, msgid, _ in additions}

        path.write_text(render(header, result + additions), encoding="utf-8")
        print(f"{language}: {len(result)} + {len(additions)} = {len(result + additions)}")
        unanswered |= calls - {(ctx, msgid) for ctx, msgid, _ in result + additions}

    if untranslated:
        print("\nno translation in the table for:")
        for row in untranslated:
            print("   ", row)

    if unanswered:
        print("\nthe iced frontend asks for pairs no catalogue carries:")
        for context, msgid in sorted(unanswered):
            print(f"    ({context!r}, {msgid!r})")

    # The sentences the frontend spells out instead of asking for. They are not a
    # failure — the port is mid-migration and a gate that blocks on it would block
    # every commit — but the number has to fall, and printing it is what makes that
    # visible. It is the one measure of how much of the interface is translated.
    spelled_out = hardcoded_strings(
        calls,
        [I18N / language / "LC_MESSAGES" / f"{DOMAIN}.po" for language in LANGUAGES],
    )
    print(f"\nsentences the iced frontend spells out instead of asking for: {spelled_out}")

    # A pair whose translation is empty prints the English source in every
    # language. The pair *exists*, so the check above cannot see it, and the port
    # asking for the wrong context lands exactly there — which is how
    # `NewsText/"News"` printed "News" in a Chinese window while
    # `NewsListPanel/"News"` carried 新闻.
    blank: list[tuple[str, str, str]] = []
    for language in LANGUAGES:
        path = I18N / language / "LC_MESSAGES" / f"{DOMAIN}.po"
        for context, msgid, msgstr in parse_po(path)[0]:
            if msgid and not msgstr and (context, msgid) in calls:
                blank.append((language, context or "", msgid))

    if blank:
        print("\npairs the frontend asks for and a catalogue leaves in English:")
        for language, context, msgid in sorted(set(blank)):
            asked = " (asked)" if (context, msgid) in calls else ""
            print(f"    {language} {context!r} {msgid!r}{asked}")

    return 1 if untranslated or unanswered else 0


if __name__ == "__main__":
    raise SystemExit(main())
