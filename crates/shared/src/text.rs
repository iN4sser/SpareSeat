//! Every text of the app in all six languages, side by side so none is forgotten.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ar,
    Pt,
    Es,
    Fr,
    De,
}
impl Lang {
    pub const ALL: [Lang; 6] = [Lang::En, Lang::Ar, Lang::Pt, Lang::Es, Lang::Fr, Lang::De];
    pub fn code(self) -> &'static str {
        ["en", "ar", "pt", "es", "fr", "de"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["English", "العربية", "Português", "Español", "Français", "Deutsch"][self as usize]
    }
    /// The setting if there is one, otherwise the language of the system.
    pub fn choose(setting: &str, system: &str) -> Lang {
        let find = |s: &str| Lang::ALL.into_iter().find(|l| s.to_lowercase().starts_with(l.code()));
        find(setting).or_else(|| find(system)).unwrap_or(Lang::En)
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tx(pub [&'static str; 6]);
impl Tx {
    pub fn get(self, l: Lang) -> &'static str {
        self.0[l as usize]
    }
}

macro_rules! texts {
    ($($name:ident = $en:literal, $ar:literal, $pt:literal, $es:literal, $fr:literal, $de:literal;)*) => {
        $(pub const $name: Tx = Tx([$en, $ar, $pt, $es, $fr, $de]);)*
        /// For the tests.
        pub const EVERY: &[(&str, Tx)] = &[$((stringify!($name), $name)),*];
    };
}
texts! {
// What others in the meeting see
RECORDING_TAG = "recording", "تسجيل", "gravando", "grabando", "enregistre", "Aufnahme";
ME = "Me", "أنا", "Eu", "Yo", "Moi", "Ich";

// The recorder's own tab
TAB_READY = "Choose what to record", "اختر ما تريد تسجيله", "Escolha o que gravar", "Elige qué grabar", "Choisissez quoi enregistrer", "Wähle, was aufgenommen wird";
TAB_HOW = "Pick a screen, a window or a tab. Turn on the switch for sound in the same box, or the meeting will be silent.", "اختر شاشة أو نافذة أو تبويبًا. فعّل خيار مشاركة الصوت في نفس المربع، وإلا فلن يُسجَّل صوت الاجتماع.", "Escolha uma tela, uma janela ou uma aba. Ative o som na mesma caixa, senão a reunião fica sem áudio.", "Elige una pantalla, una ventana o una pestaña. Activa el sonido en el mismo cuadro o la reunión quedará muda.", "Choisissez un écran, une fenêtre ou un onglet. Activez le son dans la même boîte, sinon la réunion sera muette.", "Wähle einen Bildschirm, ein Fenster oder einen Tab. Schalte dort auch den Ton ein, sonst bleibt die Aufnahme stumm.";
TAB_CHOOSE = "Choose and start", "اختر وابدأ", "Escolher e começar", "Elegir y empezar", "Choisir et démarrer", "Auswählen und starten";
TAB_RUNNING = "SpareSeat is recording", "SpareSeat يسجّل الآن", "O SpareSeat está gravando", "SpareSeat está grabando", "SpareSeat enregistre", "SpareSeat nimmt auf";
TAB_KEEP = "Keep this open until you are done. You can cover it with other windows.", "اترك هذه النافذة مفتوحة حتى تنتهي. يمكنك تغطيتها بنوافذ أخرى.", "Deixe isto aberto até terminar. Outras janelas podem ficar por cima.", "Déjalo abierto hasta que termines. Puedes taparlo con otras ventanas.", "Laissez cette fenêtre ouverte jusqu'à la fin. Vous pouvez la recouvrir.", "Lass dieses Fenster offen, bis du fertig bist. Andere Fenster dürfen es verdecken.";
TAB_REFUSED = "Nothing was shared. Try again. On a Mac, first allow your browser under System Settings, Privacy & Security, Screen Recording.", "لم تتم مشاركة شيء. حاول مرة أخرى. على Mac اسمح أولًا للمتصفح من إعدادات النظام، الخصوصية والأمان، تسجيل الشاشة.", "Nada foi compartilhado. Tente de novo. No Mac, permita antes o navegador em Ajustes do Sistema, Privacidade e Segurança, Gravação de Tela.", "No se compartió nada. Inténtalo de nuevo. En Mac, permite antes el navegador en Ajustes del Sistema, Privacidad y seguridad, Grabación de pantalla.", "Rien n'a été partagé. Réessayez. Sur Mac, autorisez d'abord le navigateur dans Réglages Système, Confidentialité et sécurité, Enregistrement de l'écran.", "Es wurde nichts freigegeben. Versuche es noch einmal. Am Mac erlaubst du es dem Browser zuerst unter Systemeinstellungen, Datenschutz & Sicherheit, Bildschirmaufnahme.";

// Around the window
HOME = "Home", "الرئيسية", "Início", "Inicio", "Accueil", "Start";
MEETINGS = "Meetings", "الاجتماعات", "Reuniões", "Reuniones", "Réunions", "Meetings";
SETTINGS = "Settings", "الإعدادات", "Configurações", "Ajustes", "Réglages", "Einstellungen";
LANGUAGE = "Language", "اللغة", "Idioma", "Idioma", "Langue", "Sprache";
BACK = "Back", "رجوع", "Voltar", "Volver", "Retour", "Zurück";
CANCEL = "Cancel", "إلغاء", "Cancelar", "Cancelar", "Annuler", "Abbrechen";
SAVE = "Save", "حفظ", "Salvar", "Guardar", "Enregistrer", "Speichern";
REMOVE = "Remove", "إزالة", "Remover", "Quitar", "Retirer", "Entfernen";
CLOSE = "Close", "إغلاق", "Fechar", "Cerrar", "Fermer", "Schließen";
STOP = "Stop", "إيقاف", "Parar", "Detener", "Arrêter", "Stopp";

// Home
HERO = "There is a seat for SpareSeat in your meeting", "في اجتماعك مقعد لـ SpareSeat", "Há um lugar para o SpareSeat na sua reunião", "Hay un asiento para SpareSeat en tu reunión", "Il y a une place pour SpareSeat dans votre réunion", "In deinem Meeting ist ein Platz für SpareSeat frei";
HERO_SUB = "It joins as a guest, records, and writes down what is said. All on this computer.", "ينضم كضيف ويسجّل ويكتب ما يُقال. كل ذلك على جهازك.", "Ele entra como convidado, grava e escreve o que é dito. Tudo neste computador.", "Entra como invitado, graba y escribe lo que se dice. Todo en este equipo.", "Il entre comme invité, enregistre et écrit ce qui se dit. Tout sur cet ordinateur.", "Es kommt als Gast dazu, nimmt auf und schreibt mit. Alles auf diesem Computer.";
LINK = "Meeting link or invitation", "رابط الاجتماع أو نص الدعوة", "Link ou convite da reunião", "Enlace o invitación de la reunión", "Lien ou invitation de la réunion", "Meeting-Link oder Einladung";
LINK_HINT = "Paste a Teams, Google Meet or Zoom link", "الصق رابط Teams أو Google Meet أو Zoom", "Cole um link do Teams, Google Meet ou Zoom", "Pega un enlace de Teams, Google Meet o Zoom", "Collez un lien Teams, Google Meet ou Zoom", "Link von Teams, Google Meet oder Zoom einfügen";
TITLE = "Title", "العنوان", "Título", "Título", "Titre", "Titel";
TITLE_HINT = "Title (optional)", "العنوان (اختياري)", "Título (opcional)", "Título (opcional)", "Titre (facultatif)", "Titel (optional)";
JOIN = "Join and record", "انضم وسجّل", "Entrar e gravar", "Entrar y grabar", "Rejoindre et enregistrer", "Beitreten und aufnehmen";
LATER = "Join later", "انضم لاحقًا", "Entrar depois", "Entrar más tarde", "Rejoindre plus tard", "Später beitreten";
WHEN = "When", "متى", "Quando", "Cuándo", "Quand", "Wann";
PLAN = "Reserve the seat", "احجز المقعد", "Reservar o lugar", "Reservar el asiento", "Réserver la place", "Platz reservieren";
PLAN_NOTE = "SpareSeat has to be open at that time.", "يجب أن يكون SpareSeat مفتوحًا في ذلك الوقت.", "O SpareSeat precisa estar aberto nessa hora.", "SpareSeat tiene que estar abierto a esa hora.", "SpareSeat doit être ouvert à ce moment-là.", "SpareSeat muss dann geöffnet sein.";
SCREEN = "Record my screen", "سجّل شاشتي", "Gravar minha tela", "Grabar mi pantalla", "Enregistrer mon écran", "Meinen Bildschirm aufnehmen";
SCREEN_SUB = "For meetings you are in yourself, in any app", "للاجتماعات التي تحضرها بنفسك في أي تطبيق", "Para reuniões em que você já está, em qualquer app", "Para reuniones en las que ya estás, en cualquier app", "Pour les réunions où vous êtes déjà, dans n'importe quelle app", "Für Meetings, in denen du selbst bist, in jeder App";
IMPORT = "Open a file", "افتح ملفًا", "Abrir um arquivo", "Abrir un archivo", "Ouvrir un fichier", "Datei öffnen";
IMPORT_SUB = "A recording to write down, or a transcript from Teams or Zoom", "تسجيل لتحويله إلى نص، أو نص جاهز من Teams أو Zoom", "Uma gravação para transcrever ou uma transcrição do Teams ou Zoom", "Una grabación para transcribir o una transcripción de Teams o Zoom", "Un enregistrement à transcrire ou une transcription de Teams ou Zoom", "Eine Aufnahme zum Verschriftlichen oder ein Transkript aus Teams oder Zoom";
COMING = "Reserved seats", "المقاعد المحجوزة", "Lugares reservados", "Asientos reservados", "Places réservées", "Reservierte Plätze";
RECENT = "Latest meetings", "آخر الاجتماعات", "Últimas reuniões", "Últimas reuniones", "Dernières réunions", "Letzte Meetings";
SEE_ALL = "See all", "عرض الكل", "Ver todas", "Ver todas", "Tout voir", "Alle ansehen";
TELL_THEM = "Tell the others that you record. Many countries require it. The guest's name always says so too.", "أخبر الحاضرين أنك تسجّل، فهذا مطلوب نظامًا في دول كثيرة. واسم الضيف يوضح ذلك دائمًا.", "Avise os outros que você grava. Muitos países exigem isso. O nome do convidado também sempre diz.", "Avisa a los demás de que grabas. Muchos países lo exigen. El nombre del invitado también lo dice siempre.", "Prévenez les autres que vous enregistrez. Beaucoup de pays l'exigent. Le nom de l'invité le dit toujours aussi.", "Sag den anderen, dass du aufnimmst. In vielen Ländern ist das Pflicht. Auch der Gastname sagt es immer.";

// Getting ready
READY_TITLE = "Two minutes to get ready", "دقيقتان للتجهيز", "Dois minutos para preparar", "Dos minutos para prepararlo", "Deux minutes pour se préparer", "In zwei Minuten startklar";
STEP_NAME = "Name your guest", "سمِّ ضيفك", "Dê um nome ao convidado", "Ponle nombre a tu invitado", "Nommez votre invité", "Gib deinem Gast einen Namen";
STEP_NAME_SUB = "This is what others see in the meeting.", "هذا ما يراه الآخرون في الاجتماع.", "É o que os outros veem na reunião.", "Es lo que los demás ven en la reunión.", "C'est ce que les autres voient dans la réunion.", "Das sehen die anderen im Meeting.";
STEP_MODEL = "Get a speech model", "نزّل نموذج الكلام", "Baixe um modelo de fala", "Descarga un modelo de voz", "Téléchargez un modèle vocal", "Lade ein Sprachmodell";
STEP_MODEL_SUB = "One download. After that, writing works without internet and without any key.", "تنزيل واحد فقط، ثم تعمل الكتابة دون إنترنت ودون أي مفتاح.", "Um só download. Depois a escrita funciona sem internet e sem nenhuma chave.", "Una sola descarga. Después la escritura funciona sin internet y sin ninguna clave.", "Un seul téléchargement. Ensuite, l'écriture marche sans internet et sans aucune clé.", "Ein Download. Danach läuft das Mitschreiben ohne Internet und ohne Schlüssel.";
WELCOME = "Choose a speech model", "اختر نموذج الكلام", "Escolha um modelo de fala", "Elige un modelo de voz", "Choisissez un modèle vocal", "Wähle ein Sprachmodell";
WELCOME_SUB = "It turns speech into text on this computer, without internet and without any key. You download it once and can change it later in the settings.", "يحوّل الكلام إلى نص على جهازك، دون إنترنت ودون أي مفتاح. تنزّله مرة واحدة ويمكنك تغييره لاحقًا من الإعدادات.", "Ele transforma a fala em texto neste computador, sem internet e sem nenhuma chave. Você baixa uma vez e pode trocar depois nas configurações.", "Convierte la voz en texto en este equipo, sin internet y sin ninguna clave. Lo descargas una vez y puedes cambiarlo después en los ajustes.", "Il transforme la parole en texte sur cet ordinateur, sans internet et sans aucune clé. Vous le téléchargez une fois et pouvez en changer plus tard dans les réglages.", "Es macht auf diesem Computer aus Sprache Text, ohne Internet und ohne Schlüssel. Du lädst es einmal und kannst es später in den Einstellungen wechseln.";
NOT_NOW = "Not now", "ليس الآن", "Agora não", "Ahora no", "Plus tard", "Nicht jetzt";
GO_ON = "Continue while it downloads", "تابِع أثناء التنزيل", "Continuar durante o download", "Seguir mientras se descarga", "Continuer pendant le téléchargement", "Weiter, während es lädt";
STEP_BROWSER = "Install Chrome, Edge or Brave", "ثبّت Chrome أو Edge أو Brave", "Instale o Chrome, Edge ou Brave", "Instala Chrome, Edge o Brave", "Installez Chrome, Edge ou Brave", "Installiere Chrome, Edge oder Brave";
STEP_BROWSER_SUB = "SpareSeat opens the meeting in a window of its own there.", "يفتح SpareSeat الاجتماع في نافذة خاصة به هناك.", "O SpareSeat abre a reunião em uma janela própria nele.", "SpareSeat abre la reunión en una ventana propia.", "SpareSeat y ouvre la réunion dans sa propre fenêtre.", "SpareSeat öffnet das Meeting dort in einem eigenen Fenster.";
GET_CHROME = "Get Chrome", "احصل على Chrome", "Baixar o Chrome", "Obtener Chrome", "Obtenir Chrome", "Chrome holen";

// During a meeting
P_OPENING = "Opening the window", "جارٍ فتح النافذة", "Abrindo a janela", "Abriendo la ventana", "Ouverture de la fenêtre", "Fenster wird geöffnet";
P_ASKING = "Asking to join", "جارٍ طلب الانضمام", "Pedindo para entrar", "Pidiendo entrar", "Demande pour rejoindre", "Bittet um Einlass";
P_LOBBY = "Waiting for the host to let it in", "بانتظار موافقة المضيف", "Esperando o anfitrião deixar entrar", "Esperando a que el anfitrión lo admita", "En attente de l'accord de l'hôte", "Wartet, bis der Host es einlässt";
P_HELP = "It needs your help", "يحتاج إلى مساعدتك", "Precisa da sua ajuda", "Necesita tu ayuda", "Il a besoin de votre aide", "Es braucht deine Hilfe";
P_RECORDING = "Recording", "يسجّل", "Gravando", "Grabando", "Enregistrement", "Nimmt auf";
P_PAUSED = "Paused", "متوقف مؤقتًا", "Pausado", "En pausa", "En pause", "Pausiert";
P_WRITING = "Writing the last words", "يكتب الكلمات الأخيرة", "Escrevendo as últimas palavras", "Escribiendo las últimas palabras", "Écriture des derniers mots", "Schreibt die letzten Worte";
PAUSE = "Pause", "إيقاف مؤقت", "Pausar", "Pausar", "Pause", "Pause";
RESUME = "Resume", "متابعة", "Continuar", "Continuar", "Reprendre", "Weiter";
STOP_LEAVE = "Stop and leave", "أوقف وغادر", "Parar e sair", "Detener y salir", "Arrêter et quitter", "Stoppen und gehen";
STOP_WRITING = "Finish now", "أنهِ الآن", "Terminar agora", "Terminar ya", "Terminer maintenant", "Jetzt beenden";
SHOW_WINDOW = "Show the meeting", "أظهر الاجتماع", "Mostrar a reunião", "Mostrar la reunión", "Afficher la réunion", "Meeting zeigen";
PEOPLE = "people", "أشخاص", "pessoas", "personas", "personnes", "Personen";
BEHIND = "{} still to write", "بقي {} للكتابة", "faltam {} para escrever", "faltan {} por escribir", "encore {} à écrire", "noch {} zu schreiben";
LIVE_EMPTY = "The first words appear a few seconds after someone speaks.", "تظهر أول الكلمات بعد ثوانٍ من بدء الحديث.", "As primeiras palavras aparecem segundos depois de alguém falar.", "Las primeras palabras aparecen unos segundos después de que alguien hable.", "Les premiers mots apparaissent quelques secondes après la prise de parole.", "Die ersten Worte erscheinen wenige Sekunden, nachdem jemand spricht.";
LIVE_NO_TEXT = "Only recording. You can make the text later.", "تسجيل فقط. يمكنك كتابة النص لاحقًا.", "Só gravando. O texto pode ser feito depois.", "Solo grabando. Puedes crear el texto después.", "Enregistrement seul. Le texte pourra être fait plus tard.", "Nur Aufnahme. Den Text kannst du später erstellen.";

// Meetings
SEARCH = "Search titles and words", "ابحث في العناوين والكلمات", "Buscar títulos e palavras", "Buscar títulos y palabras", "Chercher titres et mots", "Titel und Wörter suchen";
NONE_YET = "Your meetings will be listed here", "ستظهر اجتماعاتك هنا", "Suas reuniões aparecerão aqui", "Aquí aparecerán tus reuniones", "Vos réunions apparaîtront ici", "Hier erscheinen deine Meetings";
NONE_YET_SUB = "Send SpareSeat to one from the home page, or open a recording you have.", "أرسل SpareSeat إلى اجتماع من الصفحة الرئيسية، أو افتح تسجيلًا لديك.", "Envie o SpareSeat a uma pela página inicial ou abra uma gravação que você tem.", "Envía SpareSeat a una desde el inicio o abre una grabación que tengas.", "Envoyez-y SpareSeat depuis l'accueil ou ouvrez un enregistrement.", "Schick SpareSeat von der Startseite in eins oder öffne eine vorhandene Aufnahme.";
NOTHING_FOUND = "Nothing matches", "لا توجد نتائج", "Nada encontrado", "Sin resultados", "Aucun résultat", "Nichts gefunden";
COPY = "Copy text", "انسخ النص", "Copiar texto", "Copiar texto", "Copier le texte", "Text kopieren";
COPIED = "Copied", "تم النسخ", "Copiado", "Copiado", "Copié", "Kopiert";
EXPORT = "Save as", "حفظ كـ", "Salvar como", "Guardar como", "Enregistrer sous", "Speichern als";
EXPORTED = "Saved in the meeting's folder", "حُفظ في مجلد الاجتماع", "Salvo na pasta da reunião", "Guardado en la carpeta de la reunión", "Enregistré dans le dossier de la réunion", "Im Ordner des Meetings gespeichert";
PLAY = "Play", "شغّل", "Reproduzir", "Reproducir", "Lire", "Abspielen";
FOLDER = "Open folder", "افتح المجلد", "Abrir pasta", "Abrir carpeta", "Ouvrir le dossier", "Ordner öffnen";
WRITE = "Make the text", "اكتب النص", "Criar o texto", "Crear el texto", "Créer le texte", "Text erstellen";
WRITE_AGAIN = "Write again", "اكتب من جديد", "Escrever de novo", "Escribir de nuevo", "Réécrire", "Neu schreiben";
WRITE_AGAIN_SUB = "Uses the model and language from the settings and replaces this text.", "يستخدم النموذج واللغة من الإعدادات ويستبدل هذا النص.", "Usa o modelo e o idioma das configurações e substitui este texto.", "Usa el modelo y el idioma de los ajustes y reemplaza este texto.", "Utilise le modèle et la langue des réglages et remplace ce texte.", "Nutzt Modell und Sprache aus den Einstellungen und ersetzt diesen Text.";
DELETE = "Delete", "حذف", "Excluir", "Eliminar", "Supprimer", "Löschen";
DELETE_ASK = "Delete this meeting? Its files go to the trash.", "حذف هذا الاجتماع؟ ستنتقل ملفاته إلى سلة المهملات.", "Excluir esta reunião? Os arquivos vão para a lixeira.", "¿Eliminar esta reunión? Sus archivos irán a la papelera.", "Supprimer cette réunion ? Ses fichiers iront à la corbeille.", "Dieses Meeting löschen? Die Dateien kommen in den Papierkorb.";
DELETED = "Deleted", "تم الحذف", "Excluída", "Eliminada", "Supprimée", "Gelöscht";
EDIT = "Edit", "تعديل", "Editar", "Editar", "Modifier", "Bearbeiten";
SPEAKER = "Speaker", "المتحدث", "Quem fala", "Quién habla", "Intervenant", "Sprecher";
RENAME = "Rename", "إعادة التسمية", "Renomear", "Cambiar nombre", "Renommer", "Umbenennen";
COMPRESS = "Compress video", "ضغط الفيديو", "Comprimir vídeo", "Comprimir video", "Compresser la vidéo", "Video verkleinern";
SMALLER = "Smaller, still sharp", "أصغر مع وضوح جيد", "Menor, ainda nítido", "Más pequeño, aún nítido", "Plus petite, toujours nette", "Kleiner, weiterhin scharf";
SMALLEST = "Smallest, less detail", "الأصغر بتفاصيل أقل", "O menor, com menos detalhe", "El más pequeño, con menos detalle", "La plus petite, moins de détails", "Am kleinsten, weniger Details";
COMPRESSING = "Making the video smaller…", "جارٍ تصغير حجم الفيديو…", "Diminuindo o vídeo…", "Reduciendo el video…", "Réduction de la vidéo…", "Das Video wird verkleinert…";
SMALL_DONE = "The smaller copy is ready.", "النسخة الأصغر جاهزة.", "A cópia menor está pronta.", "La copia más pequeña está lista.", "La copie plus petite est prête.", "Die kleinere Kopie ist fertig.";
SMALL_SUB = "It is beside the original, and Share sends it. If you replace the original, that goes to the trash.", "هي بجانب الأصل، وزر المشاركة يرسلها. وإذا استبدلت الأصل فسينتقل إلى سلة المهملات.", "Ela está ao lado do original, e Compartilhar envia essa cópia. Se você substituir o original, ele vai para a lixeira.", "Está junto al original, y Compartir envía esta copia. Si reemplazas el original, irá a la papelera.", "Elle est à côté de l'original, et Partager envoie cette copie. Si vous remplacez l'original, il va à la corbeille.", "Sie liegt neben dem Original, und Teilen schickt diese Kopie. Wenn du das Original ersetzt, kommt es in den Papierkorb.";
SMALL_SUB_FILE = "It is in the meeting's folder, and Share sends it. Your own file stays as it is.", "هي في مجلد الاجتماع، وزر المشاركة يرسلها. ويبقى ملفك كما هو.", "Ela está na pasta da reunião, e Compartilhar envia essa cópia. O seu arquivo fica como está.", "Está en la carpeta de la reunión, y Compartir envía esta copia. Tu archivo queda como está.", "Elle est dans le dossier de la réunion, et Partager envoie cette copie. Votre fichier reste tel quel.", "Sie liegt im Ordner des Meetings, und Teilen schickt diese Kopie. Deine eigene Datei bleibt, wie sie ist.";
REPLACE = "Replace the original", "استبدل الأصل", "Substituir o original", "Reemplazar el original", "Remplacer l'original", "Original ersetzen";
REPLACED = "The smaller video took its place", "حلّ الفيديو الأصغر محل الأصل", "O vídeo menor tomou o lugar dele", "El video más pequeño ocupó su lugar", "La vidéo plus petite l'a remplacé", "Das kleinere Video hat seinen Platz";
SHARE = "Share", "مشاركة", "Compartilhar", "Compartir", "Partager", "Teilen";
SHARE_RECORDING = "Recording", "التسجيل", "Gravação", "Grabación", "Enregistrement", "Aufnahme";
SHARE_BOTH = "Recording and text", "التسجيل والنص", "Gravação e texto", "Grabación y texto", "Enregistrement et texte", "Aufnahme und Text";
SHARE_FOLDER = "Here are the files. Drag them into the app you want.", "هذه هي الملفات. اسحبها إلى التطبيق الذي تريده.", "Aqui estão os arquivos. Arraste-os para o aplicativo que quiser.", "Aquí están los archivos. Arrástralos a la aplicación que quieras.", "Voici les fichiers. Faites-les glisser dans l'application voulue.", "Hier sind die Dateien. Zieh sie in das gewünschte Programm.";
NAME_ALL = "Use this name for every line without one", "استخدم هذا الاسم لكل سطر بلا اسم", "Usar este nome em todas as linhas sem nome", "Usar este nombre en todas las líneas sin nombre", "Utiliser ce nom pour toutes les lignes sans nom", "Diesen Namen für alle Zeilen ohne Namen nehmen";
EVERYWHERE = "Rename this speaker everywhere", "غيّر اسم هذا المتحدث في كل النص", "Renomear em todo o texto", "Cambiar el nombre en todo el texto", "Renommer partout", "Überall umbenennen";
NO_TEXT = "This meeting has no text yet.", "لا يوجد نص لهذا الاجتماع بعد.", "Esta reunião ainda não tem texto.", "Esta reunión todavía no tiene texto.", "Cette réunion n'a pas encore de texte.", "Dieses Meeting hat noch keinen Text.";

// Settings: the guest
S_GUEST = "Guest", "الضيف", "Convidado", "Invitado", "Invité", "Gast";
NAME = "Name in the meeting", "الاسم في الاجتماع", "Nome na reunião", "Nombre en la reunión", "Nom dans la réunion", "Name im Meeting";
NAME_HINT = "For example: Nasser's notes", "مثال: ملاحظات ناصر", "Por exemplo: Notas do Nasser", "Por ejemplo: Notas de Nasser", "Par exemple : Notes de Nasser", "Zum Beispiel: Nassers Notizen";
SEEN_AS = "Others see: {}", "يظهر للآخرين: {}", "Os outros veem: {}", "Los demás ven: {}", "Les autres voient : {}", "Andere sehen: {}";
PICTURE = "Profile picture", "الصورة الشخصية", "Foto do perfil", "Foto de perfil", "Photo de profil", "Profilbild";
PICTURE_CHOOSE = "Choose a picture", "اختر صورة", "Escolher uma foto", "Elegir una foto", "Choisir une photo", "Bild wählen";
PICTURE_SHOW = "Show the picture in the meeting", "أظهر الصورة في الاجتماع", "Mostrar a foto na reunião", "Mostrar la foto en la reunión", "Afficher la photo dans la réunion", "Bild im Meeting zeigen";
PICTURE_SUB = "It is sent as the guest's camera, with a red recording light. Your real camera and microphone stay off.", "تُعرض ككاميرا الضيف مع ضوء تسجيل أحمر. كاميرتك وميكروفونك الحقيقيان يبقيان مغلقين.", "Vai como a câmera do convidado, com uma luz vermelha de gravação. Sua câmera e seu microfone ficam desligados.", "Se envía como la cámara del invitado, con una luz roja de grabación. Tu cámara y tu micrófono siguen apagados.", "Elle sert de caméra à l'invité, avec un voyant rouge. Votre caméra et votre micro restent éteints.", "Es wird als Kamera des Gasts gezeigt, mit rotem Aufnahmelicht. Deine echte Kamera und dein Mikrofon bleiben aus.";
ACCOUNT = "Join with an account", "انضم بحساب", "Entrar com uma conta", "Entrar con una cuenta", "Rejoindre avec un compte", "Mit einem Konto beitreten";
ACCOUNT_SUB = "For meetings that refuse guests. The meeting then shows the account's own name and picture. A separate account is best.", "للاجتماعات التي ترفض الضيوف. سيظهر حينها اسم الحساب وصورته. يُفضّل حساب مستقل.", "Para reuniões que recusam convidados. Aí aparecem o nome e a foto da conta. O melhor é uma conta separada.", "Para reuniones que no admiten invitados. Se ven el nombre y la foto de la cuenta. Mejor una cuenta aparte.", "Pour les réunions qui refusent les invités. Le nom et la photo du compte s'affichent alors. Mieux vaut un compte à part.", "Für Meetings, die keine Gäste zulassen. Dann erscheinen Name und Bild des Kontos. Am besten ein eigenes Konto.";
SIGN_IN = "Sign in to {}", "سجّل الدخول إلى {}", "Entrar no {}", "Iniciar sesión en {}", "Se connecter à {}", "Bei {} anmelden";
SIGN_OUT = "Forget all accounts", "انسَ كل الحسابات", "Esquecer todas as contas", "Olvidar todas las cuentas", "Oublier tous les comptes", "Alle Konten vergessen";
SIGNED_OUT = "All accounts are forgotten", "تم نسيان كل الحسابات", "Todas as contas foram esquecidas", "Se olvidaron todas las cuentas", "Tous les comptes sont oubliés", "Alle Konten sind vergessen";
SIGN_IN_NOTE = "Close the sign-in window before you join a meeting.", "أغلق نافذة تسجيل الدخول قبل الانضمام إلى اجتماع.", "Feche a janela de login antes de entrar em uma reunião.", "Cierra la ventana de inicio de sesión antes de entrar en una reunión.", "Fermez la fenêtre de connexion avant de rejoindre une réunion.", "Schließ das Anmeldefenster, bevor du einem Meeting beitrittst.";

// Settings: joining
S_JOIN = "Joining and leaving", "الانضمام والمغادرة", "Entrar e sair", "Entrar y salir", "Rejoindre et quitter", "Beitreten und gehen";
BROWSER = "Browser", "المتصفح", "Navegador", "Navegador", "Navigateur", "Browser";
AUTO = "Automatic", "تلقائي", "Automático", "Automático", "Automatique", "Automatisch";
OTHER_FILE = "Another program…", "برنامج آخر…", "Outro programa…", "Otro programa…", "Autre programme…", "Anderes Programm …";
LOBBY_WAIT = "Wait in the lobby for up to", "انتظر في غرفة الانتظار حتى", "Esperar no lobby por até", "Esperar en la sala hasta", "Attendre dans la salle d'attente jusqu'à", "Im Wartebereich höchstens";
ALONE = "Leave when alone for", "غادر عند البقاء وحيدًا لمدة", "Sair quando ficar só por", "Salir al quedarse solo durante", "Quitter une fois seul depuis", "Gehen, wenn allein seit";
QUIET = "Leave after silence of", "غادر بعد صمت لمدة", "Sair após silêncio de", "Salir tras un silencio de", "Quitter après un silence de", "Gehen nach Stille von";
LONGEST = "Never record longer than", "لا تسجّل أكثر من", "Nunca gravar mais que", "No grabar nunca más de", "Ne jamais enregistrer plus de", "Nie länger aufnehmen als";
MINUTES = "min", "دقيقة", "min", "min", "min", "Min.";
HOURS = "h", "ساعة", "h", "h", "h", "Std.";
ZERO_NEVER = "0 means never", "0 تعني أبدًا", "0 significa nunca", "0 significa nunca", "0 signifie jamais", "0 bedeutet nie";
INSIDE = "Show the meeting inside SpareSeat, without a browser window", "أظهر الاجتماع داخل SpareSeat دون نافذة متصفح", "Mostrar a reunião dentro do SpareSeat, sem janela do navegador", "Mostrar la reunión dentro de SpareSeat, sin ventana del navegador", "Afficher la réunion dans SpareSeat, sans fenêtre de navigateur", "Das Meeting in SpareSeat zeigen, ohne Browserfenster";
INSIDE_SUB = "The others see the guest either way.", "يرى الآخرون الضيف في الحالتين.", "Os outros veem o convidado de qualquer forma.", "Los demás ven al invitado en ambos casos.", "Les autres voient l'invité dans tous les cas.", "Die anderen sehen den Gast in jedem Fall.";
VIEW = "The meeting", "الاجتماع", "A reunião", "La reunión", "La réunion", "Das Meeting";
VIEW_HELP = "Press and type right in the picture.", "اضغط واكتب داخل الصورة مباشرة.", "Clique e digite direto na imagem.", "Pulsa y escribe directamente en la imagen.", "Cliquez et écrivez directement dans l'image.", "Klicke und schreibe direkt im Bild.";
WINDOW_OUT = "Open in a window", "افتحه في نافذة", "Abrir em uma janela", "Abrir en una ventana", "Ouvrir dans une fenêtre", "In einem Fenster öffnen";
WINDOW_BACK = "Back into SpareSeat", "أعده إلى SpareSeat", "Voltar ao SpareSeat", "Volver a SpareSeat", "Remettre dans SpareSeat", "Zurück in SpareSeat";
HEAR = "Play the meeting's sound on this computer", "شغّل صوت الاجتماع على هذا الجهاز", "Tocar o som da reunião neste computador", "Reproducir el sonido de la reunión en este equipo", "Jouer le son de la réunion sur cet ordinateur", "Meeting-Ton auf diesem Computer abspielen";
HEAR_SUB = "The recording has sound either way.", "التسجيل يحتوي على الصوت في الحالتين.", "A gravação tem som de qualquer forma.", "La grabación tiene sonido en ambos casos.", "L'enregistrement a du son dans tous les cas.", "Die Aufnahme hat in jedem Fall Ton.";

// Settings: recording
S_RECORD = "Recording", "التسجيل", "Gravação", "Grabación", "Enregistrement", "Aufnahme";
KEEP = "What to keep", "ما الذي يُحفظ", "O que guardar", "Qué guardar", "Que garder", "Was behalten";
KEEP_VIDEO = "Video and sound", "فيديو وصوت", "Vídeo e som", "Vídeo y sonido", "Vidéo et son", "Video und Ton";
KEEP_SOUND_ONLY = "Sound only", "صوت فقط", "Só som", "Solo sonido", "Son seul", "Nur Ton";
KEEP_TEXT = "Text only", "نص فقط", "Só texto", "Solo texto", "Texte seul", "Nur Text";
QUALITY = "Picture size", "حجم الصورة", "Tamanho da imagem", "Tamaño de imagen", "Taille de l'image", "Bildgröße";
FPS = "Pictures per second", "صور في الثانية", "Imagens por segundo", "Imágenes por segundo", "Images par seconde", "Bilder pro Sekunde";
FORMAT = "File type", "نوع الملف", "Tipo de arquivo", "Tipo de archivo", "Type de fichier", "Dateityp";
MICROPHONE = "Add my microphone when I record my screen", "أضف ميكروفوني عند تسجيل شاشتي", "Incluir meu microfone ao gravar minha tela", "Añadir mi micrófono al grabar mi pantalla", "Ajouter mon micro quand j'enregistre mon écran", "Mein Mikrofon bei Bildschirmaufnahmen dazunehmen";

// Settings: text
S_TEXT = "Text", "النص", "Texto", "Texto", "Texte", "Text";
TRANSCRIBE = "Write down what is said", "اكتب ما يُقال", "Escrever o que é dito", "Escribir lo que se dice", "Écrire ce qui se dit", "Mitschreiben, was gesagt wird";
SOURCE = "Where the text comes from", "مصدر النص", "De onde vem o texto", "De dónde sale el texto", "D'où vient le texte", "Woher der Text kommt";
SOURCE_COMPUTER = "This computer listens", "هذا الجهاز يستمع", "Este computador ouve", "Este equipo escucha", "Cet ordinateur écoute", "Dieser Computer hört zu";
SOURCE_CAPTIONS = "The meeting's captions", "تعليقات الاجتماع النصية", "As legendas da reunião", "Los subtítulos de la reunión", "Les sous-titres de la réunion", "Untertitel des Meetings";
SOURCE_SUB = "Captions need no model and little power, but the meeting has to offer them in the right language.", "التعليقات النصية لا تحتاج إلى نموذج، لكن يجب أن يوفرها الاجتماع باللغة الصحيحة.", "As legendas dispensam modelo e gastam pouco, mas a reunião precisa oferecê-las no idioma certo.", "Los subtítulos no necesitan modelo y gastan poco, pero la reunión debe ofrecerlos en el idioma correcto.", "Les sous-titres n'exigent ni modèle ni puissance, mais la réunion doit les proposer dans la bonne langue.", "Untertitel brauchen kein Modell und wenig Leistung, aber das Meeting muss sie in der richtigen Sprache anbieten.";
MODEL = "Speech model", "نموذج الكلام", "Modelo de fala", "Modelo de voz", "Modèle vocal", "Sprachmodell";
ADVISED = "Best for this computer", "الأنسب لهذا الجهاز", "Ideal para este computador", "Ideal para este equipo", "Idéal pour cet ordinateur", "Passt zu diesem Computer";
DOWNLOAD = "Download", "تنزيل", "Baixar", "Descargar", "Télécharger", "Laden";
USE = "Use", "استخدم", "Usar", "Usar", "Utiliser", "Verwenden";
IN_USE = "In use", "مستخدم", "Em uso", "En uso", "Utilisé", "Aktiv";
SPOKEN = "Spoken language", "لغة الحديث", "Idioma falado", "Idioma hablado", "Langue parlée", "Gesprochene Sprache";
SPOKEN_AUTO = "Find out by itself", "يتعرّف عليها تلقائيًا", "Descobrir sozinho", "Detectar solo", "Détecter seul", "Selbst erkennen";
TRANSLATE = "Translate everything to English", "ترجم كل شيء إلى الإنجليزية", "Traduzir tudo para o inglês", "Traducir todo al inglés", "Tout traduire en anglais", "Alles ins Englische übersetzen";
TRANSLATE_SUB = "Works with every model except Fast large.", "يعمل مع كل النماذج عدا الكبير السريع.", "Funciona com todos os modelos, menos o Grande rápido.", "Funciona con todos los modelos salvo Grande rápido.", "Marche avec tous les modèles sauf Grand rapide.", "Geht mit jedem Modell außer Groß und schnell.";
NAMES = "Write who is speaking", "اكتب اسم المتحدث", "Escrever quem fala", "Escribir quién habla", "Écrire qui parle", "Dazuschreiben, wer spricht";
NAMES_SUB = "The names come from the meeting's captions, so SpareSeat turns them on for itself. They may show in the video.", "تُؤخذ الأسماء من التعليقات النصية، لذلك يفعّلها SpareSeat لنفسه، وقد تظهر في الفيديو.", "Os nomes vêm das legendas, então o SpareSeat as liga só para si. Elas podem aparecer no vídeo.", "Los nombres salen de los subtítulos, así que SpareSeat los activa solo para sí. Pueden verse en el vídeo.", "Les noms viennent des sous-titres, que SpareSeat active pour lui seul. Ils peuvent apparaître dans la vidéo.", "Die Namen kommen aus den Untertiteln, die SpareSeat nur für sich einschaltet. Sie können im Video zu sehen sein.";
HINTS = "Names and words to expect", "أسماء وكلمات متوقعة", "Nomes e palavras esperados", "Nombres y palabras esperados", "Noms et mots attendus", "Erwartete Namen und Wörter";
HINTS_SUB = "Helps with spelling. Separate them with commas.", "يساعد على الكتابة الصحيحة. افصل بينها بفواصل.", "Ajuda na grafia. Separe com vírgulas.", "Ayuda con la ortografía. Sepáralos con comas.", "Aide à l'orthographe. Séparez-les par des virgules.", "Hilft bei der Schreibweise. Mit Kommas trennen.";
THREADS = "Processor cores for writing", "أنوية المعالج للكتابة", "Núcleos do processador para escrever", "Núcleos del procesador para escribir", "Cœurs du processeur pour l'écriture", "Prozessorkerne fürs Schreiben";
ZERO_AUTO = "0 means automatic", "0 تعني تلقائي", "0 significa automático", "0 significa automático", "0 signifie automatique", "0 bedeutet automatisch";

// Settings: files
S_FILES = "Files", "الملفات", "Arquivos", "Archivos", "Fichiers", "Dateien";
SAVE_IN = "Save recordings in", "احفظ التسجيلات في", "Salvar gravações em", "Guardar grabaciones en", "Enregistrer dans", "Aufnahmen speichern in";
CHANGE = "Change", "تغيير", "Mudar", "Cambiar", "Changer", "Ändern";
FILE_NAME = "File name", "اسم الملف", "Nome do arquivo", "Nombre del archivo", "Nom du fichier", "Dateiname";
FILE_NAME_SUB = "You can use {date}, {time}, {title} and {platform}.", "يمكنك استخدام {date} و{time} و{title} و{platform}.", "Você pode usar {date}, {time}, {title} e {platform}.", "Puedes usar {date}, {time}, {title} y {platform}.", "Vous pouvez utiliser {date}, {time}, {title} et {platform}.", "Du kannst {date}, {time}, {title} und {platform} verwenden.";
OWN_FOLDER = "A folder for each meeting", "مجلد لكل اجتماع", "Uma pasta para cada reunião", "Una carpeta para cada reunión", "Un dossier par réunion", "Ein Ordner für jedes Meeting";
EXPORTS_LABEL = "Save the text as", "احفظ النص بصيغة", "Salvar o texto como", "Guardar el texto como", "Enregistrer le texte en", "Text speichern als";
STAMPS = "Write the time beside the text", "اكتب الوقت بجانب النص", "Escrever a hora ao lado do texto", "Escribir la hora junto al texto", "Écrire l'heure à côté du texte", "Zeit neben den Text schreiben";
KEEP_WAV = "Keep the sound so the text can be written again", "احتفظ بالصوت لإعادة كتابة النص", "Guardar o som para poder escrever de novo", "Guardar el sonido para poder reescribir el texto", "Garder le son pour pouvoir réécrire le texte", "Ton behalten, um den Text neu schreiben zu können";
KEEP_WAV_SUB = "About 115 MB for an hour.", "نحو 115 ميغابايت للساعة.", "Cerca de 115 MB por hora.", "Unos 115 MB por hora.", "Environ 115 Mo par heure.", "Etwa 115 MB pro Stunde.";

// Settings: the app
S_APP = "App", "التطبيق", "Aplicativo", "Aplicación", "Application", "App";
THEME = "Look", "المظهر", "Aparência", "Apariencia", "Apparence", "Aussehen";
DARK = "Dark", "داكن", "Escuro", "Oscuro", "Sombre", "Dunkel";
LIGHT = "Light", "فاتح", "Claro", "Claro", "Clair", "Hell";
AS_SYSTEM = "Same as the system", "مثل النظام", "Igual ao sistema", "Como el sistema", "Comme le système", "Wie das System";
NOTIFY = "Tell me when it joins, needs me or is done", "أخبرني عند الانضمام أو الحاجة إليّ أو الانتهاء", "Avisar quando entrar, precisar de mim ou terminar", "Avisarme cuando entre, me necesite o termine", "Me prévenir quand il entre, a besoin de moi ou a fini", "Bescheid geben, wenn es drin ist, mich braucht oder fertig ist";
UPDATES = "Look for updates when the app opens", "ابحث عن التحديثات عند فتح التطبيق", "Procurar atualizações ao abrir", "Buscar actualizaciones al abrir", "Chercher les mises à jour à l'ouverture", "Beim Öffnen nach Updates suchen";
CHECK_NOW = "Check now", "تحقّق الآن", "Verificar agora", "Comprobar ahora", "Vérifier maintenant", "Jetzt prüfen";
LATEST = "You have the latest version", "لديك أحدث إصدار", "Você tem a versão mais recente", "Tienes la última versión", "Vous avez la dernière version", "Du hast die neueste Version";
NEW_VERSION = "Version {} is here", "الإصدار {} متوفر", "A versão {} chegou", "Ya está la versión {}", "La version {} est là", "Version {} ist da";
UPDATE_NOW = "Update and restart", "حدّث وأعد التشغيل", "Atualizar e reiniciar", "Actualizar y reiniciar", "Mettre à jour et redémarrer", "Aktualisieren und neu starten";
OPEN_PAGE = "Open the download page", "افتح صفحة التنزيل", "Abrir a página de download", "Abrir la página de descarga", "Ouvrir la page de téléchargement", "Download-Seite öffnen";
RESET = "Restore all settings", "استعادة كل الإعدادات", "Restaurar as configurações", "Restaurar los ajustes", "Rétablir les réglages", "Alle Einstellungen zurücksetzen";
RESET_ASK = "Set everything back to how it was at first? Meetings and models stay.", "إعادة كل الإعدادات كما كانت في البداية؟ تبقى الاجتماعات والنماذج.", "Voltar tudo ao estado inicial? As reuniões e os modelos ficam.", "¿Volver todo al estado inicial? Las reuniones y los modelos se quedan.", "Tout remettre comme au début ? Les réunions et les modèles restent.", "Alles auf den Anfang zurücksetzen? Meetings und Modelle bleiben.";
VERSION = "Version", "الإصدار", "Versão", "Versión", "Version", "Version";
SOURCE_CODE = "Source code", "الكود المصدري", "Código-fonte", "Código fuente", "Code source", "Quellcode";
HELP = "Tutorial", "شرح الاستخدام", "Tutorial", "Tutorial", "Tutoriel", "Anleitung";

// Notifications
N_JOINED = "It is in the meeting and recording", "دخل الاجتماع وبدأ التسجيل", "Entrou na reunião e está gravando", "Está en la reunión y grabando", "Il est dans la réunion et enregistre", "Es ist im Meeting und nimmt auf";
N_DONE = "The meeting is ready", "الاجتماع جاهز", "A reunião está pronta", "La reunión está lista", "La réunion est prête", "Das Meeting ist fertig";
}

/// Turns an error code into a sentence that says what to do.
pub fn error(code: &str, l: Lang) -> String {
    // Some codes carry details, such as the file and the reason.
    if let Some((code, more)) = code.split_once('|') {
        return format!("{} \u{2068}({more})\u{2069}", error(code, l));
    }
    let t = match code {
        "link" => Tx(["This is not a Teams, Google Meet or Zoom link. Copy it from the invitation again.", "هذا ليس رابط Teams أو Google Meet أو Zoom. انسخه من الدعوة مرة أخرى.", "Isto não é um link do Teams, Google Meet ou Zoom. Copie de novo do convite.", "Esto no es un enlace de Teams, Google Meet o Zoom. Cópialo otra vez de la invitación.", "Ce n'est pas un lien Teams, Google Meet ou Zoom. Copiez-le à nouveau depuis l'invitation.", "Das ist kein Link von Teams, Google Meet oder Zoom. Kopiere ihn noch einmal aus der Einladung."]),
        "no-browser" => Tx(["No Chrome, Edge or Brave was found. Install one, or choose it in the settings.", "لم يُعثر على Chrome أو Edge أو Brave. ثبّت أحدها أو اختره من الإعدادات.", "Nenhum Chrome, Edge ou Brave foi encontrado. Instale um ou escolha nas configurações.", "No se encontró Chrome, Edge ni Brave. Instala uno o elígelo en los ajustes.", "Ni Chrome, ni Edge, ni Brave trouvé. Installez-en un ou choisissez-le dans les réglages.", "Kein Chrome, Edge oder Brave gefunden. Installiere einen oder wähle ihn in den Einstellungen."]),
        "browser" => Tx(["The browser did not open. Try another one in the settings.", "لم يُفتح المتصفح. جرّب متصفحًا آخر من الإعدادات.", "O navegador não abriu. Tente outro nas configurações.", "El navegador no se abrió. Prueba otro en los ajustes.", "Le navigateur ne s'est pas ouvert. Essayez-en un autre dans les réglages.", "Der Browser ging nicht auf. Probiere in den Einstellungen einen anderen."]),
        "browser-open" => Tx(["A SpareSeat browser window is still open. Close it and try again.", "ما زالت نافذة متصفح تابعة لـ SpareSeat مفتوحة. أغلقها وحاول مرة أخرى.", "Uma janela do navegador do SpareSeat ainda está aberta. Feche e tente de novo.", "Todavía hay abierta una ventana del navegador de SpareSeat. Ciérrala e inténtalo de nuevo.", "Une fenêtre de navigateur de SpareSeat est encore ouverte. Fermez-la et réessayez.", "Ein Browserfenster von SpareSeat ist noch offen. Schließ es und versuche es erneut."]),
        "compress" => Tx(["The video could not be made smaller. The original is unchanged.", "تعذّر تصغير الفيديو. والأصل لم يتغير.", "Não foi possível diminuir o vídeo. O original não mudou.", "No se pudo reducir el video. El original no cambió.", "La vidéo n'a pas pu être réduite. L'original est intact.", "Das Video ließ sich nicht verkleinern. Das Original ist unverändert."]),
        "small-already" => Tx(["This video is as small as it gets.", "هذا الفيديو صغير أصلًا ولا يمكن تصغيره أكثر.", "Este vídeo já está no menor tamanho.", "Este video ya no puede ser más pequeño.", "Cette vidéo est déjà aussi petite que possible.", "Dieses Video ist schon so klein, wie es geht."]),
        "busy" => Tx(["SpareSeat is already busy. Finish that first.", "SpareSeat مشغول الآن. أنهِ ذلك أولًا.", "O SpareSeat já está ocupado. Termine isso antes.", "SpareSeat ya está ocupado. Termina eso primero.", "SpareSeat est déjà occupé. Terminez d'abord.", "SpareSeat ist schon beschäftigt. Beende das zuerst."]),
        "closed" => Tx(["The meeting window was closed before the recording began.", "أُغلقت نافذة الاجتماع قبل بدء التسجيل.", "A janela da reunião foi fechada antes de a gravação começar.", "La ventana de la reunión se cerró antes de empezar a grabar.", "La fenêtre de la réunion a été fermée avant le début de l'enregistrement.", "Das Meeting-Fenster wurde geschlossen, bevor die Aufnahme begann."]),
        "capture" => Tx(["The browser did not allow recording. Try another browser in the settings.", "لم يسمح المتصفح بالتسجيل. جرّب متصفحًا آخر من الإعدادات.", "O navegador não permitiu gravar. Tente outro nas configurações.", "El navegador no permitió grabar. Prueba otro en los ajustes.", "Le navigateur n'a pas permis l'enregistrement. Essayez-en un autre dans les réglages.", "Der Browser hat die Aufnahme nicht erlaubt. Probiere in den Einstellungen einen anderen."]),
        "denied" => Tx(["The host did not let SpareSeat in. Ask them, or record your own screen.", "لم يسمح المضيف بدخول SpareSeat. اطلب منه ذلك، أو سجّل شاشتك.", "O anfitrião não deixou o SpareSeat entrar. Peça a ele ou grave sua própria tela.", "El anfitrión no dejó entrar a SpareSeat. Pídeselo o graba tu propia pantalla.", "L'hôte n'a pas laissé entrer SpareSeat. Demandez-lui ou enregistrez votre écran.", "Der Host hat SpareSeat nicht eingelassen. Frag nach oder nimm deinen eigenen Bildschirm auf."]),
        "lobby" => Tx(["Nobody let SpareSeat in. You can allow a longer wait in the settings.", "لم يسمح أحد بدخول SpareSeat. يمكنك زيادة مدة الانتظار من الإعدادات.", "Ninguém deixou o SpareSeat entrar. Você pode aumentar a espera nas configurações.", "Nadie dejó entrar a SpareSeat. Puedes alargar la espera en los ajustes.", "Personne n'a laissé entrer SpareSeat. Vous pouvez allonger l'attente dans les réglages.", "Niemand hat SpareSeat eingelassen. In den Einstellungen kannst du länger warten lassen."]),
        "not-found" => Tx(["The meeting was not found. The link may be old, or the meeting has not started.", "لم يُعثر على الاجتماع. قد يكون الرابط قديمًا أو لم يبدأ الاجتماع بعد.", "A reunião não foi encontrada. O link pode ser antigo ou ela ainda não começou.", "No se encontró la reunión. El enlace puede ser antiguo o aún no ha empezado.", "Réunion introuvable. Le lien est peut-être ancien ou elle n'a pas commencé.", "Das Meeting wurde nicht gefunden. Der Link ist vielleicht alt, oder es hat noch nicht begonnen."]),
        "sign-in" => Tx(["This meeting wants an account. Sign in once in the meeting picture, or join with an account from the settings.", "هذا الاجتماع يتطلب حسابًا. سجّل الدخول في صورة الاجتماع، أو فعّل الانضمام بحساب من الإعدادات.", "Esta reunião pede uma conta. Entre na imagem da reunião ou use uma conta nas configurações.", "Esta reunión pide una cuenta. Inicia sesión en la imagen de la reunión o usa una cuenta desde los ajustes.", "Cette réunion demande un compte. Connectez-vous dans l'image de la réunion ou activez un compte dans les réglages.", "Dieses Meeting verlangt ein Konto. Melde dich im Bild des Meetings an oder nutze ein Konto in den Einstellungen."]),
        "guests-refused" => Tx(["Google Meet does not let guests into this meeting. Join with an account from the settings, or record your own screen.", "لا يسمح Google Meet للضيوف بدخول هذا الاجتماع. انضم بحساب من الإعدادات، أو سجّل شاشتك.", "O Google Meet não deixa convidados entrarem nesta reunião. Use uma conta nas configurações ou grave sua tela.", "Google Meet no admite invitados en esta reunión. Usa una cuenta desde los ajustes o graba tu pantalla.", "Google Meet refuse les invités dans cette réunion. Utilisez un compte dans les réglages ou enregistrez votre écran.", "Google Meet lässt keine Gäste in dieses Meeting. Nutze ein Konto in den Einstellungen oder nimm deinen Bildschirm auf."]),
        "zoom-bots" => Tx(["Zoom does not allow helper apps in this meeting. Sign in as yourself in the meeting picture, or join in the Zoom app and record your screen.", "لا يسمح Zoom بالتطبيقات المساعدة في هذا الاجتماع. سجّل الدخول بنفسك في صورة الاجتماع، أو انضم من تطبيق Zoom وسجّل شاشتك.", "O Zoom não permite apps auxiliares nesta reunião. Entre com sua conta na imagem da reunião ou use o app do Zoom e grave sua tela.", "Zoom no permite apps de ayuda en esta reunión. Inicia sesión en la imagen de la reunión o entra con la app de Zoom y graba tu pantalla.", "Zoom n'autorise pas les apps d'assistance dans cette réunion. Connectez-vous dans l'image de la réunion ou utilisez l'app Zoom et enregistrez votre écran.", "Zoom erlaubt in diesem Meeting keine Hilfsprogramme. Melde dich im Bild des Meetings selbst an oder nutze die Zoom-App und nimm deinen Bildschirm auf."]),
        "person" => Tx(["Teams wants to see that a person is there. Solve the check in the meeting picture.", "يريد Teams التأكد من وجود شخص. أكمل التحقق في صورة الاجتماع.", "O Teams quer confirmar que há uma pessoa. Resolva a verificação na imagem da reunião.", "Teams quiere comprobar que hay una persona. Resuelve la verificación en la imagen de la reunión.", "Teams veut vérifier qu'une personne est là. Répondez au contrôle dans l'image de la réunion.", "Teams möchte sehen, dass ein Mensch da ist. Löse die Prüfung im Bild des Meetings."]),
        "passcode" => Tx(["The meeting wants a passcode. Type it in the meeting picture.", "الاجتماع يطلب رمز مرور. اكتبه في صورة الاجتماع.", "A reunião pede um código. Digite na imagem da reunião.", "La reunión pide un código. Escríbelo en la imagen de la reunión.", "La réunion demande un code. Saisissez-le dans l'image de la réunion.", "Das Meeting verlangt einen Kenncode. Gib ihn im Bild des Meetings ein."]),
        "stuck" => Tx(["Nothing moves in the meeting picture. Join there by hand, and the recording starts by itself.", "لا يحدث شيء في صورة الاجتماع. انضم من هناك يدويًا وسيبدأ التسجيل تلقائيًا.", "Nada acontece na imagem da reunião. Entre por ela à mão e a gravação começa sozinha.", "No avanza nada en la imagen de la reunión. Entra a mano y la grabación empezará sola.", "Rien ne bouge dans l'image de la réunion. Rejoignez à la main, l'enregistrement démarrera seul.", "Im Bild des Meetings tut sich nichts. Tritt dort von Hand bei, die Aufnahme startet dann von selbst."]),
        "choose-screen" => Tx(["Choose what to record in the window that opened, and turn on its sound.", "اختر ما تريد تسجيله في النافذة التي فُتحت، وفعّل مشاركة الصوت.", "Escolha o que gravar na janela que abriu e ative o som.", "Elige qué grabar en la ventana que se abrió y activa el sonido.", "Choisissez quoi enregistrer dans la fenêtre ouverte et activez le son.", "Wähle im geöffneten Fenster, was aufgenommen wird, und schalte den Ton ein."]),
        "no-meeting-sound" => Tx(["Only your microphone is recorded, because sound was not shared. Stop and start again to change that.", "يُسجَّل ميكروفونك فقط لأن الصوت لم تتم مشاركته. أوقف وابدأ من جديد لتغيير ذلك.", "Só o seu microfone está sendo gravado, pois o som não foi compartilhado. Pare e comece de novo para mudar.", "Solo se graba tu micrófono, porque no se compartió el sonido. Detén y empieza de nuevo para cambiarlo.", "Seul votre micro est enregistré, car le son n'a pas été partagé. Arrêtez et recommencez pour changer.", "Nur dein Mikrofon wird aufgenommen, weil kein Ton freigegeben wurde. Stoppe und starte neu, um das zu ändern."]),
        "no-model" => Tx(["No speech model is installed. Download one in the settings under Text.", "لا يوجد نموذج كلام. نزّل واحدًا من الإعدادات ضمن النص.", "Nenhum modelo de fala instalado. Baixe um nas configurações, em Texto.", "No hay ningún modelo de voz instalado. Descarga uno en los ajustes, en Texto.", "Aucun modèle vocal installé. Téléchargez-en un dans les réglages, sous Texte.", "Es ist kein Sprachmodell installiert. Lade eins in den Einstellungen unter Text."]),
        "model" => Tx(["The speech model could not be opened. Remove it and download it again.", "تعذّر فتح نموذج الكلام. أزله ونزّله من جديد.", "Não foi possível abrir o modelo de fala. Remova e baixe de novo.", "No se pudo abrir el modelo de voz. Quítalo y descárgalo de nuevo.", "Le modèle vocal n'a pas pu s'ouvrir. Retirez-le et téléchargez-le à nouveau.", "Das Sprachmodell ließ sich nicht öffnen. Entferne es und lade es neu."]),
        "no-speech" => Tx(["No speech was heard in this recording.", "لم يُسمع أي كلام في هذا التسجيل.", "Nenhuma fala foi ouvida nesta gravação.", "No se oyó a nadie hablar en esta grabación.", "Aucune parole n'a été entendue dans cet enregistrement.", "In dieser Aufnahme war keine Sprache zu hören."]),
        "no-captions" => Tx(["The meeting showed no captions. The sound is kept, so you can still make the text here.", "لم يعرض الاجتماع تعليقات نصية. الصوت محفوظ، ويمكنك كتابة النص من هنا.", "A reunião não mostrou legendas. O som foi guardado, então você ainda pode criar o texto aqui.", "La reunión no mostró subtítulos. El sonido está guardado, así que aún puedes crear el texto aquí.", "La réunion n'a pas affiché de sous-titres. Le son est gardé, vous pouvez encore créer le texte ici.", "Das Meeting zeigte keine Untertitel. Der Ton ist da, du kannst den Text also noch hier erstellen."]),
        "no-sound" => Tx(["The sound of this meeting was not kept, so the text cannot be written again.", "لم يُحفظ صوت هذا الاجتماع، لذلك لا يمكن كتابة النص من جديد.", "O som desta reunião não foi guardado, então não dá para escrever de novo.", "El sonido de esta reunión no se guardó, así que no se puede reescribir el texto.", "Le son de cette réunion n'a pas été gardé, le texte ne peut pas être réécrit.", "Der Ton dieses Meetings wurde nicht behalten, der Text kann nicht neu geschrieben werden."]),
        "files-in-use" => Tx(["The title is new, but the files kept their old name because another app is using them. Close it and rename again.", "تغيّر العنوان، لكن الملفات بقيت باسمها القديم لأن تطبيقًا آخر يستخدمها. أغلقه وأعد التسمية.", "O título mudou, mas os arquivos mantiveram o nome antigo porque outro aplicativo os está usando. Feche-o e renomeie de novo.", "El título cambió, pero los archivos conservan su nombre porque otra aplicación los está usando. Ciérrala y vuelve a cambiar el nombre.", "Le titre a changé, mais les fichiers gardent leur ancien nom car une autre application les utilise. Fermez-la et renommez à nouveau.", "Der Titel ist neu, aber die Dateien behalten ihren alten Namen, weil ein anderes Programm sie benutzt. Schließe es und benenne noch einmal um."]),
        "unfinished" => Tx(["The text was stopped early. Write it again to get the rest.", "أُوقفت كتابة النص مبكرًا. اكتبه من جديد للحصول على البقية.", "O texto foi interrompido. Escreva de novo para ter o resto.", "El texto se detuvo antes de tiempo. Escríbelo de nuevo para tener el resto.", "Le texte a été arrêté trop tôt. Réécrivez-le pour avoir la suite.", "Das Schreiben wurde vorzeitig gestoppt. Schreib neu, um den Rest zu bekommen."]),
        "sound" => Tx(["This file could not be read. MP4, M4A, MP3, WAV, FLAC, MOV, VTT and SRT work.", "تعذّرت قراءة هذا الملف. الصيغ المدعومة: MP4 وM4A وMP3 وWAV وFLAC وMOV وVTT وSRT.", "Não foi possível ler este arquivo. Funcionam MP4, M4A, MP3, WAV, FLAC, MOV, VTT e SRT.", "No se pudo leer este archivo. Sirven MP4, M4A, MP3, WAV, FLAC, MOV, VTT y SRT.", "Ce fichier est illisible. MP4, M4A, MP3, WAV, FLAC, MOV, VTT et SRT conviennent.", "Diese Datei ließ sich nicht lesen. MP4, M4A, MP3, WAV, FLAC, MOV, VTT und SRT gehen."]),
        "captions" => Tx(["There is no text in this file.", "لا يوجد نص في هذا الملف.", "Não há texto neste arquivo.", "No hay texto en este archivo.", "Il n'y a pas de texte dans ce fichier.", "In dieser Datei ist kein Text."]),
        "picture" => Tx(["This picture could not be read. Use a PNG, JPEG or WebP file.", "تعذّرت قراءة هذه الصورة. استخدم ملف PNG أو JPEG أو WebP.", "Não foi possível ler esta foto. Use PNG, JPEG ou WebP.", "No se pudo leer esta foto. Usa PNG, JPEG o WebP.", "Cette image est illisible. Utilisez un fichier PNG, JPEG ou WebP.", "Dieses Bild ließ sich nicht lesen. Nimm PNG, JPEG oder WebP."]),
        "folder" => Tx(["The folder for recordings cannot be used. Choose another one in the settings.", "لا يمكن استخدام مجلد التسجيلات. اختر مجلدًا آخر من الإعدادات.", "A pasta das gravações não pode ser usada. Escolha outra nas configurações.", "No se puede usar la carpeta de grabaciones. Elige otra en los ajustes.", "Le dossier des enregistrements est inutilisable. Choisissez-en un autre dans les réglages.", "Der Ordner für Aufnahmen ist nicht nutzbar. Wähle in den Einstellungen einen anderen."]),
        "disk" => Tx(["The disk is full or cannot be written to.", "القرص ممتلئ أو لا يمكن الكتابة عليه.", "O disco está cheio ou não aceita gravação.", "El disco está lleno o no se puede escribir en él.", "Le disque est plein ou protégé.", "Der Datenträger ist voll oder nicht beschreibbar."]),
        "network" => Tx(["The internet connection failed. Check it and try again.", "فشل الاتصال بالإنترنت. تحقّق منه وحاول مرة أخرى.", "A conexão falhou. Verifique e tente de novo.", "Falló la conexión a internet. Revísala e inténtalo de nuevo.", "La connexion internet a échoué. Vérifiez-la et réessayez.", "Die Internetverbindung ist abgebrochen. Prüfe sie und versuche es erneut."]),
        "checksum" => Tx(["The download arrived damaged and was thrown away. Try again.", "وصل التنزيل تالفًا وتم التخلص منه. حاول مرة أخرى.", "O download chegou danificado e foi descartado. Tente de novo.", "La descarga llegó dañada y se descartó. Inténtalo de nuevo.", "Le téléchargement est arrivé abîmé et a été jeté. Réessayez.", "Der Download kam beschädigt an und wurde verworfen. Versuche es erneut."]),
        "update" => Tx(["The update did not work. Try again later.", "لم ينجح التحديث. حاول لاحقًا.", "A atualização não funcionou. Tente mais tarde.", "La actualización no funcionó. Inténtalo más tarde.", "La mise à jour a échoué. Réessayez plus tard.", "Das Update hat nicht geklappt. Versuche es später."]),
        "unpublished" => Tx(["No public version is out yet.", "لم يصدر أي إصدار عام بعد.", "Ainda não há versão pública.", "Todavía no hay ninguna versión pública.", "Aucune version publique pour l'instant.", "Es gibt noch keine öffentliche Version."]),
        "missing-file" => Tx(["The file is no longer there.", "الملف لم يعد موجودًا.", "O arquivo não está mais lá.", "El archivo ya no está.", "Le fichier n'est plus là.", "Die Datei ist nicht mehr da."]),
        "trash" => Tx(["The files could not be moved to the trash, so nothing was deleted.", "تعذّر نقل الملفات إلى سلة المهملات، لذلك لم يُحذف شيء.", "Não foi possível mover os arquivos para a lixeira, então nada foi excluído.", "No se pudieron mover los archivos a la papelera, así que no se eliminó nada.", "Les fichiers n'ont pas pu aller à la corbeille, rien n'a été supprimé.", "Die Dateien ließen sich nicht in den Papierkorb legen, es wurde nichts gelöscht."]),
        "past" => Tx(["Choose a time that is still to come.", "اختر وقتًا لم يأتِ بعد.", "Escolha uma hora que ainda não passou.", "Elige una hora que aún no haya pasado.", "Choisissez une heure à venir.", "Wähle eine Zeit, die noch kommt."]),
        "save" => Tx(["The file could not be saved. Check the folder and the free space.", "تعذّر حفظ الملف. تحقّق من المجلد والمساحة الفارغة.", "Não foi possível salvar o arquivo. Verifique a pasta e o espaço livre.", "No se pudo guardar el archivo. Revisa la carpeta y el espacio libre.", "Le fichier n'a pas pu être enregistré. Vérifiez le dossier et l'espace libre.", "Die Datei ließ sich nicht speichern. Prüfe Ordner und freien Platz."]),
        _ => Tx(["Something went wrong. Try again.", "حدث خطأ ما. حاول مرة أخرى.", "Algo deu errado. Tente de novo.", "Algo salió mal. Inténtalo de nuevo.", "Un problème est survenu. Réessayez.", "Etwas ist schiefgelaufen. Versuche es erneut."]),
    };
    t.get(l).to_owned()
}

/// Name and description of a speech model.
pub fn model(id: &str) -> (Tx, Tx) {
    match id {
        "tiny" => (Tx(["Tiny", "الأصغر", "Mínimo", "Mínimo", "Minuscule", "Winzig"]), Tx(["Very fast, many mistakes", "سريع جدًا مع أخطاء كثيرة", "Muito rápido, muitos erros", "Muy rápido, muchos errores", "Très rapide, beaucoup d'erreurs", "Sehr schnell, viele Fehler"])),
        "base" => (Tx(["Basic", "أساسي", "Básico", "Básico", "De base", "Einfach"]), Tx(["Fast, good for clear English", "سريع وجيد للإنجليزية الواضحة", "Rápido, bom para inglês claro", "Rápido, bueno para inglés claro", "Rapide, bien pour un anglais clair", "Schnell, gut für klares Englisch"])),
        "small" => (Tx(["Small", "صغير", "Pequeno", "Pequeño", "Petit", "Klein"]), Tx(["Good for most languages", "جيد لأغلب اللغات", "Bom para a maioria dos idiomas", "Bueno para la mayoría de idiomas", "Bien pour la plupart des langues", "Gut für die meisten Sprachen"])),
        "medium" => (Tx(["Medium", "متوسط", "Médio", "Mediano", "Moyen", "Mittel"]), Tx(["More accurate, slow without a fast processor", "أدق، لكنه بطيء دون معالج سريع", "Mais preciso, lento sem um processador rápido", "Más preciso, lento sin un procesador rápido", "Plus précis, lent sans processeur rapide", "Genauer, langsam ohne schnellen Prozessor"])),
        "large-v3-turbo-q5_0" => (Tx(["Fast large", "الكبير السريع", "Grande rápido", "Grande rápido", "Grand rapide", "Groß und schnell"]), Tx(["Very accurate, best for Arabic on newer computers", "دقيق جدًا، والأفضل للعربية على الأجهزة الحديثة", "Muito preciso, ideal em computadores novos", "Muy preciso, ideal en equipos nuevos", "Très précis, idéal sur un ordinateur récent", "Sehr genau, ideal auf neueren Computern"])),
        _ => (Tx(["Large", "الكبير", "Grande", "Grande", "Grand", "Groß"]), Tx(["The most accurate and the slowest", "الأدق والأبطأ", "O mais preciso e o mais lento", "El más preciso y el más lento", "Le plus précis et le plus lent", "Am genauesten und am langsamsten"])),
    }
}

/// Languages that people may speak in a meeting: code and own name.
pub const SPOKEN_LIST: [(&str, &str); 30] = [
    ("ar", "العربية"), ("en", "English"), ("pt", "Português"), ("es", "Español"), ("fr", "Français"), ("de", "Deutsch"),
    ("bn", "বাংলা"), ("zh", "中文"), ("cs", "Čeština"), ("da", "Dansk"), ("nl", "Nederlands"), ("fa", "فارسی"), ("fi", "Suomi"),
    ("tl", "Filipino"), ("el", "Ελληνικά"), ("he", "עברית"), ("hi", "हिन्दी"), ("id", "Bahasa Indonesia"), ("it", "Italiano"),
    ("ja", "日本語"), ("ko", "한국어"), ("no", "Norsk"), ("pl", "Polski"), ("ro", "Română"), ("ru", "Русский"), ("sv", "Svenska"),
    ("tr", "Türkçe"), ("uk", "Українська"), ("ur", "اردو"), ("vi", "Tiếng Việt"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nothing_is_missing() {
        for (name, t) in EVERY {
            for l in Lang::ALL {
                let s = t.get(l);
                assert!(!s.trim().is_empty(), "{name} {l:?}");
                assert_eq!(s.contains("{}"), t.get(Lang::En).contains("{}"), "{name} {l:?}");
                assert!(!s.contains('—'), "{name} {l:?}");
            }
        }
    }
    #[test]
    fn picks_a_language() {
        assert_eq!(Lang::choose("auto", "ar-SA"), Lang::Ar);
        assert_eq!(Lang::choose("de", "ar-SA"), Lang::De);
        assert_eq!(Lang::choose("auto", "ja"), Lang::En);
    }
}
