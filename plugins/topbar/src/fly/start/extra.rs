//! What Start's search finds besides the names of apps: names typed without their accents, and the pages of Settings.

use super::*;

/// `lower` (lower case) without the accents of Latin letters: "configurações" -> "configuracoes". Every other letter stays.
pub(super) fn plain(lower: &str) -> String {
    let mut out = String::with_capacity(lower.len());
    for c in lower.chars() {
        out.push(match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'ç' | 'ć' | 'č' | 'ĉ' | 'ċ' => 'c',
            'ď' | 'đ' => 'd',
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
            'ğ' | 'ĝ' | 'ġ' | 'ģ' => 'g',
            'í' | 'ì' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
            'ł' | 'ĺ' | 'ļ' | 'ľ' => 'l',
            'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
            'ŕ' | 'ř' => 'r',
            'ś' | 'š' | 'ş' | 'ș' | 'ŝ' => 's',
            'ť' | 'ţ' | 'ț' => 't',
            'ú' | 'ù' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
            'ý' | 'ÿ' => 'y',
            'ź' | 'ż' | 'ž' => 'z',
            '\u{300}'..='\u{36f}' => continue, // an accent written as a character of its own
            c => c,
        });
    }
    out
}

/// Whether every word of `q` starts a word of `text`; both without accents. Words under three letters ("de", "of") do not
/// count: they would bring too many.
pub(super) fn words_start(text: &str, q: &str) -> bool {
    let mut terms = q.split_whitespace().filter(|t| t.chars().count() >= 3).peekable();
    terms.peek().is_some() && terms.all(|t| text.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(t)))
}

/// Whether every word of `q` starts a word of `text`, one of five letters or more also with one typing error: a wrong, extra,
/// missing or swapped letter, but not the first one. Both without accents. Paths and addresses are no misspelt names.
pub(super) fn almost(text: &str, q: &str) -> bool {
    if q.contains(|c: char| !c.is_alphanumeric() && c != ' ') {
        return false;
    }
    let words: Vec<Vec<char>> = text.split(|c: char| !c.is_alphanumeric()).map(|w| w.chars().collect()).collect();
    let mut terms = q.split(' ').filter(|t| !t.is_empty()).map(|t| t.chars().collect::<Vec<char>>()).peekable();
    terms.peek().is_some() && terms.all(|t| words.iter().any(|w| w.starts_with(&t) || t.len() >= 5 && one_error(w, &t)))
}

/// Whether `word` starts with `typed` once a single error after its first letter is put right.
fn one_error(word: &[char], typed: &[char]) -> bool {
    let same = word.iter().zip(typed).take_while(|(a, b)| a == b).count();
    let (w, t) = (&word[same..], &typed[same..]);
    if same == 0 || t.is_empty() {
        return same > 0;
    }
    let after = |s: &[char], n: usize| s.get(n..).unwrap_or_default().to_vec();
    w.starts_with(&t[1..]) // an extra letter
        || !w.is_empty() && (w[1..].starts_with(&t[1..]) || w[1..].starts_with(t)) // a wrong one, a missing one
        || w.len() > 1 && t.len() > 1 && w[0] == t[1] && w[1] == t[0] && after(w, 2).starts_with(&after(t, 2)) // two swapped
}

/// The icon of a Settings page: the one of the Settings app, for the address itself has none.
pub(in crate::fly) const SETTINGS_ICON: &str = r"shell:AppsFolder\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel";

/// (address, name, other words that find it: English and Portuguese, lower case and without accents)
fn pages() -> [(&'static str, &'static str, &'static str); 49] {
    [
        ("display", t!("Экран", "Display", pt: "Tela"), "monitor screen resolution scale brightness resolucao escala brilho video second external segundo externo"),
        ("nightlight", t!("Ночной свет", "Night light", pt: "Luz noturna"), "blue azul"),
        ("sound", t!("Звук", "Sound", pt: "Som"), "audio volume speaker microphone alto falante microfone"),
        ("notifications", t!("Уведомления", "Notifications", pt: "Notificações"), "alerts avisos alertas"),
        ("powersleep", t!("Питание и спящий режим", "Power & sleep", pt: "Energia e suspensão"), "battery bateria hibernar suspender"),
        ("storagesense", t!("Память устройства", "Storage", pt: "Armazenamento"), "disk space disco espaco limpeza"),
        ("multitasking", t!("Многозадачность", "Multitasking", pt: "Multitarefa"), "snap windows desktops janelas ajustar"),
        ("clipboard", t!("Буфер обмена", "Clipboard", pt: "Área de transferência"), "copy paste history copiar colar historico"),
        ("remotedesktop", t!("Удалённый рабочий стол: параметры", "Remote Desktop settings", pt: "Configurações da Área de Trabalho Remota"), "rdp remoto acesso"),
        ("about", t!("О системе", "About your PC", pt: "Sobre o computador"), "system windows specs version name sistema versao nome memoria processador especificacoes"),
        ("bluetooth", t!("Bluetooth и устройства", "Bluetooth & devices", pt: "Bluetooth e dispositivos"), "pair headset parear fone"),
        ("printers", t!("Принтеры и сканеры", "Printers & scanners", pt: "Impressoras e scanners"), "print imprimir"),
        ("mousetouchpad", t!("Мышь", "Mouse", pt: "Mouse"), "pointer cursor ponteiro"),
        ("typing", t!("Ввод", "Typing", pt: "Digitação"), "keyboard spelling teclado ortografia"),
        ("autoplay", t!("Автозапуск носителей", "AutoPlay", pt: "Reprodução automática"), "usb pendrive"),
        ("network-status", t!("Состояние сети", "Network status", pt: "Status da rede"), "internet connection ip dns conexao"),
        ("network-wifi", t!("Wi-Fi", "Wi-Fi", pt: "Wi-Fi"), "wifi wireless rede sem fio"),
        ("network-ethernet", t!("Ethernet", "Ethernet", pt: "Ethernet"), "cable network rede cabo ip"),
        ("network-vpn", t!("VPN", "VPN", pt: "VPN"), "network rede"),
        ("network-proxy", t!("Прокси-сервер", "Proxy", pt: "Proxy"), "network rede"),
        ("personalization-background", t!("Фон рабочего стола", "Desktop background", pt: "Plano de fundo"), "wallpaper papel parede"),
        ("colors", t!("Цвета", "Colors", pt: "Cores"), "dark light mode accent escuro claro modo"),
        ("lockscreen", t!("Экран блокировки", "Lock screen", pt: "Tela de bloqueio"), ""),
        ("themes", t!("Темы", "Themes", pt: "Temas"), "icons desktop icones"),
        ("fonts", t!("Шрифты", "Fonts", pt: "Fontes"), "letras"),
        ("appsfeatures", t!("Приложения и возможности", "Apps & features", pt: "Aplicativos e recursos"), "uninstall programs remove desinstalar programas remover"),
        ("defaultapps", t!("Приложения по умолчанию", "Default apps", pt: "Aplicativos padrão"), "browser programs navegador programas"),
        ("optionalfeatures", t!("Дополнительные компоненты", "Optional features", pt: "Recursos opcionais"), "windows"),
        ("startupapps", t!("Автозагрузка", "Startup apps", pt: "Aplicativos de inicialização"), "autostart boot iniciar automaticamente"),
        ("yourinfo", t!("Ваши данные", "Your info", pt: "Suas informações"), "account picture user conta foto usuario"),
        ("signinoptions", t!("Варианты входа", "Sign-in options", pt: "Opções de entrada"), "change password pin fingerprint mudar trocar senha digital login"),
        ("otherusers", t!("Другие пользователи", "Other users", pt: "Outros usuários"), "switch account family trocar conta familia"),
        ("dateandtime", t!("Дата и время", "Date & time", pt: "Data e hora"), "clock timezone relogio fuso horario"),
        ("regionlanguage", t!("Язык и регион", "Language & region", pt: "Idioma e região"), "keyboard layout teclado lingua"),
        ("easeofaccess-display", t!("Специальные возможности", "Accessibility", pt: "Acessibilidade"), "text size contrast texto tamanho contraste"),
        ("privacy", t!("Конфиденциальность", "Privacy", pt: "Privacidade"), "permissions permissoes"),
        ("privacy-webcam", t!("Доступ к камере", "Camera access", pt: "Acesso à câmera"), "webcam privacy privacidade"),
        ("privacy-microphone", t!("Доступ к микрофону", "Microphone access", pt: "Acesso ao microfone"), "privacy privacidade"),
        ("windowsupdate", t!("Центр обновления Windows", "Windows Update", pt: "Windows Update"), "updates atualizacao atualizacoes atualizar"),
        ("recovery", t!("Восстановление", "Recovery", pt: "Recuperação"), "reset restore restaurar redefinir"),
        ("troubleshoot", t!("Устранение неполадок", "Troubleshoot", pt: "Solução de problemas"), "fix repair reparar corrigir"),
        ("network-mobilehotspot", t!("Мобильный хот-спот", "Mobile hotspot", pt: "Hotspot móvel"), "share internet wifi compartilhar roteador"),
        ("network-airplanemode", t!("Режим \"в самолёте\"", "Airplane mode", pt: "Modo avião"), "flight wireless sem fio"),
        ("gaming-gamemode", t!("Режим игры", "Game Mode", pt: "Modo de Jogo"), "games gaming jogos"),
        ("activation", t!("Активация Windows", "Windows activation", pt: "Ativação do Windows"), "license product key licenca chave produto"),
        ("privacy-location", t!("Доступ к местоположению", "Location access", pt: "Acesso à localização"), "gps privacy privacidade"),
        ("mobile-devices", t!("Телефон: параметры", "Phone settings", pt: "Configurações do telefone"), "android iphone mobile celular"),
        ("quiethours", t!("Фокусировка внимания", "Focus assist", pt: "Assistente de foco"), "do not disturb quiet nao perturbe silencioso"),
        ("apps-volume", t!("Микшер звука", "Sound mixer", pt: "Mixer de som"), "mixador"),
    ]
}

/// Other words that find some of Windows' own programs, by the end of their path; written like those of `pages`.
const PROGRAM_WORDS: [(&str, &str); 8] = [
    (r"\sysdm.cpl", "environment variables computer name restore point variaveis ambiente nome computador ponto restauracao"),
    (r"\ncpa.cpl", "adapter ip dns adaptador placa"),
    (r"\diskmgmt.msc", "partition format drive particionar particao formatar unidade"),
    (r"\devmgmt.msc", "driver drivers hardware placa"),
    (r"\snipping tool.lnk", "screenshot print screen captura tela recorte recortar"),
    (r"\microsoft.windowsstore_8wekyb3d8bbwe!app", "loja"),
    (r"\microsoft.windows.computer", "this my computer pc este meu computador"),
    (r"\microsoft.windows.sechealthui_cw5n1h2txyewy!sechealthui", "antivirus virus defender protection protecao ameacas"),
];

/// Whether every word of `q` starts a word of an entry's name (`plain_name`) or of its other words ("change pin", "modo jogo").
pub(super) fn words_find(plain_name: &str, words: &str, q: &str) -> bool {
    !words.is_empty() && words_start(&format!("{plain_name} {words}"), q)
}

/// Adds the pages of Settings to the finished list: only a search shows them. A page with the name of an app is left out.
/// Windows' own programs get their other words.
pub(super) fn add_settings(apps: &mut Vec<AppEntry>) {
    for a in apps.iter_mut() {
        let path = a.path_str.to_lowercase();
        if let Some((_, words)) = PROGRAM_WORDS.iter().find(|(end, _)| path.ends_with(end)) {
            a.words = words;
        }
    }
    let have: HashSet<String> = apps.iter().filter(|a| !a.is_group).map(|a| a.lower.clone()).collect();
    for (page, name, words) in pages() {
        let mut a = AppEntry::new(name.to_string(), wide(&format!("ms-settings:{page}")), false);
        if !have.contains(&a.lower) {
            a.search_only = true;
            a.words = words;
            apps.push(a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::filter::search;

    fn app(name: &str) -> AppEntry {
        AppEntry::new(name.into(), wide(&format!(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\{name}.lnk")), false)
    }

    fn found(apps: &[AppEntry], q: &str) -> Vec<String> {
        search(apps, q, |_| 0).into_iter().map(|i| apps[i].name.clone()).collect()
    }

    #[test]
    fn accents_do_not_matter_on_either_side() {
        let apps = [app("Configurações"), app("Calculo Facil"), app("Gerenciador de Impressão")];
        for q in ["configuracoes", "configurações", "configuraçoes"] {
            assert_eq!(found(&apps, q), ["Configurações"], "{q}");
        }
        assert_eq!(found(&apps, "cálculo"), ["Calculo Facil"]);
        assert_eq!(found(&apps, "impressao gerenciador"), ["Gerenciador de Impressão"]);
        assert_eq!(plain("a\u{301}й"), "aй"); // only Latin letters lose anything
    }

    #[test]
    fn one_typing_error_is_forgiven_when_nothing_else_matches() {
        let apps = [app("Calculadora"), app("Google Chrome"), app("Painel de Controle"), app("Word")];
        for (q, name) in [
            ("calculatora", "Calculadora"), ("calculladora", "Calculadora"), ("calcladora", "Calculadora"), ("claculadora", "Calculadora"),
            ("calci", "Calculadora"), ("chorme", "Google Chrome"), ("gogle chrome", "Google Chrome"), ("painel de contorle", "Painel de Controle"), ("wordx", "Word"),
            ("wrod", ""),        // four letters are too few
            ("xalculadora", ""), // the first letter counts
            ("caculatora", ""),  // two errors
            ("chorme.exe", ""), ("chorme xyz", ""),
        ] {
            let want: &[&str] = if name.is_empty() { &[] } else { &[name] };
            assert_eq!(found(&apps, q), want, "{q}");
        }
        // a right match keeps the misspelt ones out
        assert_eq!(found(&[app("Notes"), app("Notas")], "notas"), ["Notas"]);
        let mut apps = vec![app("Bluetooth Tool")];
        add_settings(&mut apps);
        let rows = search(&apps, "blutooth", |_| 0);
        assert_eq!(rows[0], 0); // the pages of Settings still come after the apps
        assert!(rows[1..].iter().any(|&i| apps[i].path_str == "ms-settings:bluetooth"));
    }

    #[test]
    fn an_app_is_found_by_its_start_menu_folder_after_the_names() {
        let mut inside = AppEntry::new("Editor".into(), wide(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Acme Studio\Editor.lnk"), false);
        inside.program = r"c:\acme\ed.exe".into();
        let apps = [inside, app("Acme Player")];
        assert_eq!(found(&apps, "acme"), ["Acme Player", "Editor"]);
        assert_eq!(found(&apps, "ac"), ["Acme Player"]); // two letters are too few for a folder
    }

    #[test]
    fn settings_pages_come_after_apps_and_answer_to_other_words() {
        let mut apps = vec![app("Bluetooth Tool"), app("Old Bluetooth Driver")];
        add_settings(&mut apps);
        let rows = search(&apps, "bluetooth", |_| 0);
        assert_eq!(rows[..2], [0, 1]);
        assert_eq!(apps[rows[2]].path_str, "ms-settings:bluetooth");
        for (q, page) in [("wallpaper", "personalization-background"), ("papel de parede", "personalization-background"), ("desinstalar", "appsfeatures"), ("resolução", "display")] {
            let hit = search(&apps, q, |_| 0).first().map(|&i| apps[i].path_str.clone()).unwrap_or_default();
            assert_eq!(hit.strip_prefix("ms-settings:").unwrap_or_default(), page, "{q}");
        }
    }

    #[test]
    fn common_words_find_windows_own_programs_and_pages() {
        let path = |name: &str, path: &str| AppEntry::new(name.into(), wide(path), false);
        let mut apps = vec![
            path("Connections", r"C:\Windows\System32\ncpa.cpl"),
            path("Microsoft Store", r"shell:AppsFolder\Microsoft.WindowsStore_8wekyb3d8bbwe!App"),
            path("System", r"C:\Windows\System32\sysdm.cpl"),
            path("Security", r"shell:AppsFolder\Microsoft.Windows.SecHealthUI_cw5n1h2txyewy!SecHealthUI"),
            app("Mixer"),
        ];
        add_settings(&mut apps);
        for (q, end) in [
            ("variáveis de ambiente", "sysdm.cpl"), ("environment variables", "sysdm.cpl"), ("antivirus", "!SecHealthUI"), ("antivírus", "!SecHealthUI"),
            ("mudar senha", "signinoptions"), ("licença", "activation"), ("segundo monitor", "display"), ("mixer", "Mixer.lnk"),
            ("wifi", "network-wifi"), ("volume", "sound"), ("programas", "appsfeatures"), ("loja", "!App"), // the best page stays first
            ("security antivirus", "!SecHealthUI"), // a word of the name and one of the others
        ] {
            let hit = search(&apps, q, |_| 0).first().map(|&i| apps[i].path_str.clone()).unwrap_or_default();
            assert!(hit.ends_with(end), "{q}: {hit}");
        }
        assert!(search(&apps, "antivirus xyz", |_| 0).is_empty());
        assert!(PROGRAM_WORDS.iter().all(|(end, words)| *end == end.to_lowercase() && *words == plain(words)));
    }

    #[test]
    fn a_settings_page_never_doubles_an_app_and_is_no_admin_target() {
        let name = pages()[0].1;
        let mut apps = vec![app(name)];
        add_settings(&mut apps);
        assert_eq!(apps.len(), pages().len());
        assert!(apps[1..].iter().all(|a| a.search_only && !a.admin_eligible() && a.words == plain(a.words)));
        let mut seen = HashSet::new();
        assert!(pages().iter().all(|p| seen.insert(p.0)));
    }
}
