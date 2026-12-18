use std::fs;
use std::path::Path;

/// Supported installer UI languages, in column order of the string table.
pub const LANGS: [&str; 5] = ["en", "it", "fr", "de", "es"];

/// All installer UI strings: identifier and translations for each entry in `LANGS`.
pub const STRINGS: &[(&str, [&str; 5])] = &[
    (
        "StrSetupTitle",
        [
            "RustBind Setup",
            "Installazione di RustBind",
            "Installation de RustBind",
            "RustBind-Setup",
            "Instalación de RustBind",
        ],
    ),
    (
        "StrNext",
        ["Next >", "Avanti >", "Suivant >", "Weiter >", "Siguiente >"],
    ),
    (
        "StrBack",
        ["< Back", "< Indietro", "< Précédent", "< Zurück", "< Atrás"],
    ),
    (
        "StrCancel",
        ["Cancel", "Annulla", "Annuler", "Abbrechen", "Cancelar"],
    ),
    (
        "StrFinish",
        ["Finish", "Fine", "Terminer", "Fertig stellen", "Finalizar"],
    ),
    (
        "StrInstall",
        [
            "Install",
            "Installa",
            "Installer",
            "Installieren",
            "Instalar",
        ],
    ),
    (
        "StrRepair",
        ["Repair", "Ripara", "Réparer", "Reparieren", "Reparar"],
    ),
    (
        "StrRemove",
        [
            "Remove",
            "Disinstalla",
            "Désinstaller",
            "Deinstallieren",
            "Desinstalar",
        ],
    ),
    (
        "StrBrowse",
        [
            "Browse...",
            "Sfoglia...",
            "Parcourir...",
            "Durchsuchen...",
            "Examinar...",
        ],
    ),
    (
        "StrRetry",
        ["Retry", "Riprova", "Réessayer", "Wiederholen", "Reintentar"],
    ),
    (
        "StrIgnore",
        ["Ignore", "Ignora", "Ignorer", "Ignorieren", "Omitir"],
    ),
    ("StrExit", ["Exit", "Esci", "Quitter", "Beenden", "Salir"]),
    ("StrYes", ["Yes", "Sì", "Oui", "Ja", "Sí"]),
    ("StrNo", ["No", "No", "Non", "Nein", "No"]),
    (
        "StrAbort",
        ["Abort", "Interrompi", "Abandonner", "Abbrechen", "Anular"],
    ),
    (
        "StrWelcomeHeading",
        [
            "Welcome to RustBind",
            "Benvenuto in RustBind",
            "Bienvenue dans RustBind",
            "Willkommen bei RustBind",
            "Bienvenido a RustBind",
        ],
    ),
    (
        "StrWelcomeBody",
        [
            "RustBind assigns global hotkeys to keyboard, text, and mouse actions. It runs in the system tray and keeps your configuration in your user profile. Click Next to continue.",
            "RustBind assegna scorciatoie globali ad azioni di tastiera, testo e mouse. Resta nella tray di sistema e salva la configurazione nel tuo profilo utente. Fai clic su Avanti per continuare.",
            "RustBind associe des raccourcis globaux à des actions clavier, texte et souris. Il s'exécute dans la zone de notification et conserve votre configuration dans votre profil utilisateur. Cliquez sur Suivant pour continuer.",
            "RustBind ordnet globalen Tastenkürzeln Aktionen für Tastatur, Text und Maus zu. Das Programm läuft im Infobereich der Taskleiste und speichert Ihre Konfiguration in Ihrem Benutzerprofil. Klicken Sie auf Weiter, um fortzufahren.",
            "RustBind asigna atajos globales a acciones de teclado, texto y ratón. Se ejecuta en la bandeja del sistema y guarda la configuración en su perfil de usuario. Haga clic en Siguiente para continuar.",
        ],
    ),
    (
        "StrWelcomeNote",
        [
            "Installs for your Windows account only — no administrator rights needed. MIT License (LICENSE.txt is installed with the program).",
            "Si installa solo per il tuo account Windows, senza privilegi di amministratore. Licenza MIT (LICENSE.txt viene installato con il programma).",
            "S'installe uniquement pour votre compte Windows, sans droits d'administrateur. Licence MIT (LICENSE.txt est installé avec le programme).",
            "Wird nur für Ihr Windows-Benutzerkonto installiert – keine Administratorrechte erforderlich. MIT-Lizenz (LICENSE.txt wird mitinstalliert).",
            "Se instala solo para su cuenta de Windows, sin permisos de administrador. Licencia MIT (LICENSE.txt se instala con el programa).",
        ],
    ),
    (
        "StrInstallDirHeading",
        [
            "Choose the installation folder",
            "Scegli la cartella di installazione",
            "Choisissez le dossier d'installation",
            "Installationsordner wählen",
            "Elija la carpeta de instalación",
        ],
    ),
    (
        "StrInstallDirBody",
        [
            "RustBind will be installed in the folder below for your account. Type a different path or click Browse to choose another folder.",
            "RustBind verrà installato nella cartella seguente per il tuo account. Digita un percorso diverso o fai clic su Sfoglia per scegliere un'altra cartella.",
            "RustBind sera installé dans le dossier ci-dessous pour votre compte. Saisissez un autre chemin ou cliquez sur Parcourir pour choisir un autre dossier.",
            "RustBind wird für Ihr Konto im unten angegebenen Ordner installiert. Geben Sie einen anderen Pfad ein oder klicken Sie auf Durchsuchen, um einen anderen Ordner zu wählen.",
            "RustBind se instalará en la carpeta siguiente para su cuenta. Escriba otra ruta o haga clic en Examinar para elegir otra carpeta.",
        ],
    ),
    (
        "StrOptionsHeading",
        [
            "Choose your options",
            "Scegli le opzioni",
            "Choisissez vos options",
            "Optionen wählen",
            "Elija sus opciones",
        ],
    ),
    (
        "StrOptionsBody",
        [
            "Select the extras you want, then click Next.",
            "Seleziona le funzionalità aggiuntive, poi fai clic su Avanti.",
            "Sélectionnez les options souhaitées, puis cliquez sur Suivant.",
            "Wählen Sie die gewünschten Extras und klicken Sie dann auf Weiter.",
            "Seleccione las opciones que desee y haga clic en Siguiente.",
        ],
    ),
    (
        "StrDesktopShortcut",
        [
            "Create a Desktop shortcut",
            "Crea un collegamento sul Desktop",
            "Créer un raccourci sur le Bureau",
            "Verknüpfung auf dem Desktop erstellen",
            "Crear un acceso directo en el Escritorio",
        ],
    ),
    (
        "StrAutostart",
        [
            "Start RustBind automatically when I sign in to Windows",
            "Avvia RustBind automaticamente all'accesso a Windows",
            "Démarrer RustBind automatiquement à l'ouverture de ma session Windows",
            "RustBind automatisch bei der Windows-Anmeldung starten",
            "Iniciar RustBind automáticamente al iniciar sesión en Windows",
        ],
    ),
    (
        "StrAddToPath",
        [
            "Add RustBind to my user PATH so rustbindctl works in any terminal",
            "Aggiungi RustBind al PATH utente per usare rustbindctl da qualsiasi terminale",
            "Ajouter RustBind au PATH de l'utilisateur pour utiliser rustbindctl dans n'importe quel terminal",
            "RustBind zum Benutzer-PATH hinzufügen, damit rustbindctl in jedem Terminal funktioniert",
            "Agregar RustBind al PATH del usuario para usar rustbindctl desde cualquier terminal",
        ],
    ),
    (
        "StrAlwaysIncluded",
        [
            "Always included: tray daemon, configurator, command-line tool, Start Menu shortcut, and license.",
            "Sempre inclusi: daemon nella tray, configuratore, strumento da riga di comando, collegamento nel Menu Start e licenza.",
            "Toujours inclus : daemon de la zone de notification, configurateur, outil en ligne de commande, raccourci dans le menu Démarrer et licence.",
            "Immer enthalten: Hintergrundprogramm, Konfigurator, Befehlszeilenprogramm, Startmenü-Verknüpfung und Lizenz.",
            "Siempre incluidos: daemon de la bandeja, configurador, herramienta de línea de comandos, acceso directo en el Menú Inicio y licencia.",
        ],
    ),
    (
        "StrDestinationLabel",
        [
            "Destination:",
            "Destinazione:",
            "Destination :",
            "Zielordner:",
            "Destino:",
        ],
    ),
    (
        "StrVerifyInstallHeading",
        [
            "Ready to install RustBind",
            "Pronto per installare RustBind",
            "Prêt à installer RustBind",
            "Bereit zur Installation von RustBind",
            "Listo para instalar RustBind",
        ],
    ),
    (
        "StrVerifyInstallBody",
        [
            "Setup will install RustBind in the folder shown below. Click Install to begin. If RustBind is running, Setup will close it first.",
            "Il programma di installazione copierà RustBind nella cartella indicata sotto. Fai clic su Installa per iniziare. Se RustBind è in esecuzione, verrà chiuso automaticamente.",
            "L'installateur va installer RustBind dans le dossier indiqué ci-dessous. Cliquez sur Installer pour commencer. Si RustBind est en cours d'exécution, il sera d'abord fermé.",
            "Das Setup installiert RustBind im unten angezeigten Ordner. Klicken Sie auf Installieren, um zu beginnen. Wenn RustBind läuft, wird es zuvor beendet.",
            "El instalador copiará RustBind en la carpeta indicada abajo. Haga clic en Instalar para empezar. Si RustBind está en ejecución, se cerrará primero.",
        ],
    ),
    (
        "StrVerifyRepairHeading",
        [
            "Ready to repair RustBind",
            "Pronto per riparare RustBind",
            "Prêt à réparer RustBind",
            "Bereit zur Reparatur von RustBind",
            "Listo para reparar RustBind",
        ],
    ),
    (
        "StrVerifyRepairBody",
        [
            "Setup will reinstall the RustBind program files. Your rules and settings are kept. Click Repair to continue.",
            "Il programma di installazione reinstallerà i file di RustBind. Regole e impostazioni non vengono modificate. Fai clic su Ripara per continuare.",
            "L'installateur va réinstaller les fichiers de RustBind. Vos règles et paramètres sont conservés. Cliquez sur Réparer pour continuer.",
            "Das Setup installiert die Programmdateien von RustBind neu. Ihre Regeln und Einstellungen bleiben erhalten. Klicken Sie auf Reparieren, um fortzufahren.",
            "El instalador reinstalará los archivos de RustBind. Sus reglas y ajustes se conservan. Haga clic en Reparar para continuar.",
        ],
    ),
    (
        "StrVerifyRemoveHeading",
        [
            "Ready to remove RustBind",
            "Pronto per disinstallare RustBind",
            "Prêt à désinstaller RustBind",
            "Bereit zur Deinstallation von RustBind",
            "Listo para desinstalar RustBind",
        ],
    ),
    (
        "StrVerifyRemoveBody",
        [
            "Setup will remove RustBind from your account. Your rules and configuration files in your user profile are kept. Click Remove to continue.",
            "Il programma di installazione rimuoverà RustBind dal tuo account. Le regole e i file di configurazione nel tuo profilo utente vengono conservati. Fai clic su Disinstalla per continuare.",
            "L'installateur va supprimer RustBind de votre compte. Vos règles et fichiers de configuration dans votre profil utilisateur sont conservés. Cliquez sur Désinstaller pour continuer.",
            "Das Setup entfernt RustBind aus Ihrem Benutzerkonto. Ihre Regeln und Konfigurationsdateien in Ihrem Benutzerprofil bleiben erhalten. Klicken Sie auf Deinstallieren, um fortzufahren.",
            "El instalador quitará RustBind de su cuenta. Sus reglas y archivos de configuración en su perfil de usuario se conservan. Haga clic en Desinstalar para continuar.",
        ],
    ),
    (
        "StrMaintenanceHeading",
        [
            "RustBind is already installed",
            "RustBind è già installato",
            "RustBind est déjà installé",
            "RustBind ist bereits installiert",
            "RustBind ya está instalado",
        ],
    ),
    (
        "StrMaintenanceBody",
        [
            "Choose what you want to do. Repair reinstalls the program files and keeps your rules and settings. Remove uninstalls RustBind and keeps your rules and configuration files.",
            "Scegli cosa vuoi fare. Ripara reinstalla i file del programma e mantiene regole e impostazioni. Disinstalla rimuove RustBind ma conserva regole e file di configurazione.",
            "Choisissez l'action à effectuer. Réparer réinstalle les fichiers du programme et conserve vos règles et paramètres. Désinstaller supprime RustBind mais conserve vos règles et fichiers de configuration.",
            "Wählen Sie, was Sie tun möchten. Reparieren installiert die Programmdateien neu und behält Ihre Regeln und Einstellungen. Deinstallieren entfernt RustBind und behält Ihre Regeln und Konfigurationsdateien.",
            "Elija qué desea hacer. Reparar reinstala los archivos del programa y conserva sus reglas y ajustes. Desinstalar quita RustBind pero conserva sus reglas y archivos de configuración.",
        ],
    ),
    (
        "StrProgressHeadingInstall",
        [
            "Installing RustBind",
            "Installazione di RustBind",
            "Installation de RustBind",
            "RustBind wird installiert",
            "Instalando RustBind",
        ],
    ),
    (
        "StrProgressBodyInstall",
        [
            "Please wait while Setup installs RustBind.",
            "Attendi mentre viene installato RustBind.",
            "Veuillez patienter pendant l'installation de RustBind.",
            "Bitte warten Sie, während RustBind installiert wird.",
            "Espere mientras se instala RustBind.",
        ],
    ),
    (
        "StrProgressHeadingRepair",
        [
            "Repairing RustBind",
            "Riparazione di RustBind",
            "Réparation de RustBind",
            "RustBind wird repariert",
            "Reparando RustBind",
        ],
    ),
    (
        "StrProgressBodyRepair",
        [
            "Please wait while Setup repairs RustBind.",
            "Attendi mentre RustBind viene riparato.",
            "Veuillez patienter pendant la réparation de RustBind.",
            "Bitte warten Sie, während RustBind repariert wird.",
            "Espere mientras se repara RustBind.",
        ],
    ),
    (
        "StrProgressHeadingRemove",
        [
            "Removing RustBind",
            "Disinstallazione di RustBind",
            "Désinstallation de RustBind",
            "RustBind wird entfernt",
            "Desinstalando RustBind",
        ],
    ),
    (
        "StrProgressBodyRemove",
        [
            "Please wait while Setup removes RustBind.",
            "Attendi mentre RustBind viene rimosso.",
            "Veuillez patienter pendant la suppression de RustBind.",
            "Bitte warten Sie, während RustBind entfernt wird.",
            "Espere mientras se desinstala RustBind.",
        ],
    ),
    (
        "StrProgressStatus",
        ["Status:", "Stato:", "État :", "Status:", "Estado:"],
    ),
    (
        "StrExitInstallHeading",
        [
            "RustBind was installed successfully",
            "RustBind è stato installato correttamente",
            "RustBind a été installé avec succès",
            "RustBind wurde erfolgreich installiert",
            "RustBind se instaló correctamente",
        ],
    ),
    (
        "StrExitInstallBody",
        [
            "You can open RustBind from the Start Menu shortcut or from the system tray. Click Finish to close Setup.",
            "Puoi aprire RustBind dal collegamento nel Menu Start o dalla tray di sistema. Fai clic su Fine per chiudere.",
            "Vous pouvez ouvrir RustBind depuis le raccourci du menu Démarrer ou depuis la zone de notification. Cliquez sur Terminer pour fermer.",
            "Sie können RustBind über die Startmenü-Verknüpfung oder den Infobereich öffnen. Klicken Sie auf Fertig stellen, um das Setup zu schließen.",
            "Puede abrir RustBind desde el acceso directo del Menú Inicio o desde la bandeja del sistema. Haga clic en Finalizar para cerrar.",
        ],
    ),
    (
        "StrExitRepairHeading",
        [
            "RustBind was repaired successfully",
            "RustBind è stato riparato correttamente",
            "RustBind a été réparé avec succès",
            "RustBind wurde erfolgreich repariert",
            "RustBind se reparó correctamente",
        ],
    ),
    (
        "StrExitRepairBody",
        [
            "Click Finish to close Setup.",
            "Fai clic su Fine per chiudere.",
            "Cliquez sur Terminer pour fermer.",
            "Klicken Sie auf Fertig stellen, um das Setup zu schließen.",
            "Haga clic en Finalizar para cerrar.",
        ],
    ),
    (
        "StrExitRemoveHeading",
        [
            "RustBind was removed",
            "RustBind è stato rimosso",
            "RustBind a été supprimé",
            "RustBind wurde entfernt",
            "RustBind se desinstaló",
        ],
    ),
    (
        "StrExitRemoveBody",
        [
            "Your rules and configuration files in your user profile were kept. Click Finish to close Setup.",
            "Le regole e i file di configurazione nel tuo profilo utente sono stati conservati. Fai clic su Fine per chiudere.",
            "Vos règles et fichiers de configuration dans votre profil utilisateur ont été conservés. Cliquez sur Terminer pour fermer.",
            "Ihre Regeln und Konfigurationsdateien in Ihrem Benutzerprofil wurden beibehalten. Klicken Sie auf Fertig stellen, um das Setup zu schließen.",
            "Sus reglas y archivos de configuración en su perfil de usuario se conservaron. Haga clic en Finalizar para cerrar.",
        ],
    ),
    (
        "StrLaunchCheckbox",
        [
            "Launch RustBind",
            "Avvia RustBind",
            "Lancer RustBind",
            "RustBind starten",
            "Iniciar RustBind",
        ],
    ),
    (
        "StrFatalHeading",
        [
            "RustBind Setup could not complete",
            "Impossibile completare l'installazione di RustBind",
            "L'installation de RustBind n'a pas pu se terminer",
            "RustBind-Setup konnte nicht abgeschlossen werden",
            "No se pudo completar la instalación de RustBind",
        ],
    ),
    (
        "StrFatalBody",
        [
            "An error occurred during setup. Any changes were rolled back. Close Setup and try again, or check the installation log for details.",
            "Si è verificato un errore durante l'installazione. Le modifiche sono state annullate. Chiudi e riprova, oppure controlla il registro di installazione.",
            "Une erreur s'est produite pendant l'installation. Les modifications ont été annulées. Fermez l'installateur et réessayez, ou consultez le journal d'installation.",
            "Beim Setup ist ein Fehler aufgetreten. Änderungen wurden zurückgenommen. Schließen Sie das Setup und versuchen Sie es erneut, oder prüfen Sie das Installationsprotokoll.",
            "Se produjo un error durante la instalación. Los cambios se revirtieron. Cierre el instalador e inténtelo de nuevo o consulte el registro de instalación.",
        ],
    ),
    (
        "StrUserExitHeading",
        [
            "RustBind Setup was cancelled",
            "Installazione di RustBind annullata",
            "Installation de RustBind annulée",
            "RustBind-Setup wurde abgebrochen",
            "Instalación de RustBind cancelada",
        ],
    ),
    (
        "StrUserExitBody",
        [
            "RustBind was not installed. Click Finish to close Setup.",
            "RustBind non è stato installato. Fai clic su Fine per chiudere.",
            "RustBind n'a pas été installé. Cliquez sur Terminer pour fermer.",
            "RustBind wurde nicht installiert. Klicken Sie auf Fertig stellen, um das Setup zu schließen.",
            "RustBind no se instaló. Haga clic en Finalizar para cerrar.",
        ],
    ),
    (
        "StrCancelConfirm",
        [
            "Are you sure you want to cancel RustBind Setup?",
            "Vuoi davvero annullare l'installazione di RustBind?",
            "Voulez-vous vraiment annuler l'installation de RustBind ?",
            "Möchten Sie das RustBind-Setup wirklich abbrechen?",
            "¿Seguro que desea cancelar la instalación de RustBind?",
        ],
    ),
    (
        "StrFilesInUseHeading",
        [
            "Some RustBind files are in use",
            "Alcuni file di RustBind sono in uso",
            "Certains fichiers de RustBind sont en cours d'utilisation",
            "Einige RustBind-Dateien werden verwendet",
            "Algunos archivos de RustBind están en uso",
        ],
    ),
    (
        "StrFilesInUseBody",
        [
            "The following applications are using files that Setup needs. Close them and click Retry, or click Ignore to continue.",
            "Le applicazioni seguenti stanno usando file necessari all'installazione. Chiudile e fai clic su Riprova, oppure fai clic su Ignora per continuare.",
            "Les applications suivantes utilisent des fichiers nécessaires à l'installation. Fermez-les et cliquez sur Réessayer, ou cliquez sur Ignorer pour continuer.",
            "Die folgenden Anwendungen verwenden Dateien, die das Setup benötigt. Schließen Sie sie und klicken Sie auf Wiederholen, oder klicken Sie auf Ignorieren, um fortzufahren.",
            "Las siguientes aplicaciones están usando archivos que necesita el instalador. Ciérrelas y haga clic en Reintentar, o haga clic en Omitir para continuar.",
        ],
    ),
    (
        "StrRMHeading",
        [
            "RustBind files are in use",
            "File di RustBind in uso",
            "Fichiers de RustBind en cours d'utilisation",
            "RustBind-Dateien werden verwendet",
            "Archivos de RustBind en uso",
        ],
    ),
    (
        "StrRMBody",
        [
            "The following applications are using files that Setup needs. Choose how to continue.",
            "Le applicazioni seguenti stanno usando file necessari all'installazione. Scegli come continuare.",
            "Les applications suivantes utilisent des fichiers nécessaires à l'installation. Choisissez comment continuer.",
            "Die folgenden Anwendungen verwenden Dateien, die das Setup benötigt. Wählen Sie, wie Sie fortfahren möchten.",
            "Las siguientes aplicaciones están usando archivos que necesita el instalador. Elija cómo continuar.",
        ],
    ),
    (
        "StrRMUse",
        [
            "Automatically close these applications and try to restart them after Setup finishes",
            "Chiudi automaticamente queste applicazioni e prova a riavviarle al termine dell'installazione",
            "Fermer automatiquement ces applications et tenter de les redémarrer une fois l'installation terminée",
            "Diese Anwendungen automatisch schließen und nach Abschluss des Setups neu starten",
            "Cerrar automáticamente estas aplicaciones e intentar reiniciarlas al finalizar la instalación",
        ],
    ),
    (
        "StrRMDoNotUse",
        [
            "Do not close these applications (a restart may be required)",
            "Non chiudere queste applicazioni (potrebbe essere necessario un riavvio)",
            "Ne pas fermer ces applications (un redémarrage peut être nécessaire)",
            "Diese Anwendungen nicht schließen (möglicherweise ist ein Neustart erforderlich)",
            "No cerrar estas aplicaciones (puede ser necesario reiniciar)",
        ],
    ),
    (
        "StrBrowseHeading",
        [
            "Change installation folder",
            "Cambia cartella di installazione",
            "Changer le dossier d'installation",
            "Installationsordner ändern",
            "Cambiar carpeta de instalación",
        ],
    ),
    (
        "StrBrowseBody",
        [
            "Select a folder from the list or type a path below.",
            "Seleziona una cartella dall'elenco o digita un percorso qui sotto.",
            "Sélectionnez un dossier dans la liste ou saisissez un chemin ci-dessous.",
            "Wählen Sie einen Ordner aus der Liste oder geben Sie unten einen Pfad ein.",
            "Seleccione una carpeta de la lista o escriba una ruta abajo.",
        ],
    ),
    (
        "StrBrowseComboLabel",
        [
            "Look in:",
            "Cartella:",
            "Regarder dans :",
            "Suchen in:",
            "Buscar en:",
        ],
    ),
    (
        "StrBrowsePathLabel",
        ["Folder:", "Cartella:", "Dossier :", "Ordner:", "Carpeta:"],
    ),
];

fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Renders `scripts/wix/locales_properties.wxi` (default English properties).
pub fn render_properties() -> String {
    let mut out = String::from("<Include xmlns=\"http://wixtoolset.org/schemas/v4/wxs\">\n");
    out.push_str(
        "<!-- Generato da xtask/src/locales.rs (cargo xtask locales). Stringhe UI predefinite in inglese; language_events.wxi applica la lingua scelta. -->\n",
    );
    for (id, values) in STRINGS {
        out.push_str(&format!(
            "    <Property Id=\"{}\" Value=\"{}\" />\n",
            id.to_uppercase(),
            escape_xml(values[0])
        ));
    }
    out.push_str("</Include>\n");
    out
}

/// Renders `scripts/wix/language_events.wxi` (Publish rows for every language).
pub fn render_events() -> String {
    let mut out = String::from("<Include xmlns=\"http://wixtoolset.org/schemas/v4/wxs\">\n");
    out.push_str(
        "<!-- Generato da xtask/src/locales.rs (cargo xtask locales). Imposta tutte le stringhe dell'interfaccia nella lingua scelta (UI_LANG). -->\n",
    );
    let mut order = 1usize;
    for (lang_index, lang) in LANGS.iter().enumerate() {
        for (id, values) in STRINGS {
            out.push_str(&format!(
                "    <Publish Dialog=\"LanguageDlg\" Control=\"Next\" Property=\"{}\" Value=\"{}\" Order=\"{}\" Condition=\"UI_LANG = &quot;{}&quot;\" />\n",
                id.to_uppercase(),
                escape_xml(values[lang_index]),
                order,
                lang
            ));
            order += 1;
        }
    }
    out.push_str("</Include>\n");
    out
}

/// Writes both WiX locale include files under `<repo>/scripts/wix/`.
pub fn write_locale_files(repo: &Path) -> Result<(), String> {
    let wix_dir = repo.join("scripts").join("wix");
    let props_path = wix_dir.join("locales_properties.wxi");
    let events_path = wix_dir.join("language_events.wxi");
    fs::write(&props_path, render_properties())
        .map_err(|e| format!("Scrittura {} fallita: {e}", props_path.display()))?;
    fs::write(&events_path, render_events())
        .map_err(|e| format!("Scrittura {} fallita: {e}", events_path.display()))?;
    println!(
        "Stringhe localizzate generate: {} chiavi, {} righe Publish ({} lingue)",
        STRINGS.len(),
        STRINGS.len() * LANGS.len(),
        LANGS.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_table_shape() {
        assert_eq!(STRINGS.len(), 64);
        for (id, values) in STRINGS {
            assert!(id.starts_with("Str"), "id inatteso: {id}");
            assert!(!values.iter().any(|v| v.is_empty()), "testo vuoto in {id}");
        }
    }

    #[test]
    fn test_escape_xml() {
        assert_eq!(
            escape_xml(r#"a & b < c > "d""#),
            "a &amp; b &lt; c &gt; &quot;d&quot;"
        );
    }

    #[test]
    fn test_rendered_includes_match_committed_files() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("repo root");
        let wix_dir = repo.join("scripts").join("wix");
        let props = fs::read_to_string(wix_dir.join("locales_properties.wxi"))
            .expect("locales_properties.wxi leggibile")
            .replace("\r\n", "\n");
        let events = fs::read_to_string(wix_dir.join("language_events.wxi"))
            .expect("language_events.wxi leggibile")
            .replace("\r\n", "\n");
        assert_eq!(props, render_properties());
        assert_eq!(events, render_events());
        assert_eq!(props.matches("<Property ").count(), STRINGS.len());
        assert_eq!(
            events.matches("<Publish ").count(),
            STRINGS.len() * LANGS.len()
        );
    }
}
