# The quick tips' texts, in Italian.

command-quick-tips-show = Mostra un suggerimento

card-title = Lo sapevi?
card-dismiss = Chiudi
card-more = Altro
card-never = Non mostrare più

tip-palette = Premi { $keys } per la palette dei comandi, che esegue qualsiasi comando o voce di menu dal suo nome, come Dividi a destra.
tip-suggestions = Mentre scrivi un comando, dopo il cursore compare il resto di uno che hai già eseguito, prima quelli di questa cartella: premi il tasto nel riquadro alla fine per accettarlo, { $keys } per nasconderlo, o fai clic sul riquadro per dimenticare il comando o disattivare i suggerimenti.
tip-zsh-autosuggestions = Se usi zsh-autosuggestions, imposta [plugins.suggestions] replace-zsh-autosuggestions = true nella configurazione per vedere al suo posto i suggerimenti di Lokyr, senza toccare i tuoi file di zsh.
tip-completions = Al prompt, premi { $keys } per vedere che cosa completa la parola che scrivi: file, cartelle, comandi, in zsh anche le opzioni di un comando, e i comandi già eseguiti. Le frecce si spostano, Invio inserisce e Tab prosegue dentro una cartella.
tip-completions-as-you-type = Imposta [plugins.completions] as-you-type = "parameters" nella configurazione, e i completamenti compaiono da soli mentre scrivi un file o una cartella dopo un comando.
tip-zsh-tab = Imposta [plugins.completions] replace-zsh-tab = true nella configurazione, e Tab al prompt di zsh apre il popup di Lokyr, al posto dell'elenco di zsh o del menu di fzf-tab.
tip-command-history = Scrivi uno spazio prima di un comando, come uno che contiene una password, e Lokyr non lo conserva né lo suggerisce mai; Cancella cronologia dei comandi… nella palette dei comandi li dimentica tutti.
tip-search = Premi { $keys } per cercare un testo nel pannello, anche nello scrollback.
tip-find-all = Premi { $keys } per cercare in tutte le schede insieme, e andare al risultato che scegli.
tip-search-filter = Nella barra di ricerca, il filtro mostra solo le righe trovate, anche quelle del nuovo output mentre arriva.
tip-triggers = Aggiungi al config una tabella [triggers.<nome>], con un pattern e un'azione, per evidenziare, notificare o segnare ogni riga di output che vi corrisponde, come gli errori di una build.
tip-split = Premi { $keys } per dividere il pannello; trascina lo spazio tra le due card per ridimensionarle, fai doppio clic per pareggiare le metà.
tip-pane-cards = Ogni pannello di un tab diviso è una card, e la sua intestazione mostra l'icona del programma, il titolo e la cartella; dai a un programma un'icona tua con [plugins.splits.icons], come lazydocker = "docker".
tip-card-buttons = La card che ha la tastiera ha dei pulsanti nell'intestazione: dividila a destra o in basso, ingrandiscila, chiudila, o apri Altro per le altre azioni, come Rendi flottante il pannello.
tip-switch-tab = Premi { $keys } per tornare al tab che hai usato prima. Tieni premuto Control e premi di nuovo Tab per andare più indietro.
tip-reopen-tab = Hai chiuso un tab per sbaglio? Premi subito { $keys } per riaverlo com'era, scrollback compreso.
tip-next-agent = Premi { $keys } per andare al prossimo agente AI che ti aspetta, in qualsiasi finestra.
tip-cycle-windows = Premi { $keys } per passare alla finestra successiva, anche a quella delle impostazioni, come fa Finestra › Passa alla finestra successiva.
tip-claude-code = Lokyr › Installa l'integrazione con Claude Code… fa dire a Claude Code alla sua scheda esattamente quando lavora, ti aspetta o ha finito.
tip-agents-list = Premi { $keys } per vedere tutti gli agenti AI di tutte le finestre, prima quelli che ti aspettano.
tip-agents = Una scheda segna l'agente AI che contiene, come Claude Code: una scintilla mentre lavora, un punto mentre ti aspetta, con la sua richiesta nel tooltip della scheda, una spunta quando ha finito.
tip-agent-status = Gli agenti che dichiarano il loro stato, come Claude Code e Codex, lo mostrano esatto sulla loro scheda: che cosa chiedono, il loro messaggio e il loro avanzamento, che la configurazione li elenchi o no.
tip-prompts = Premi { $keys } per tornare al prompt del comando precedente.
tip-copy-mode = Premi { $keys } per la modalità copia: i tasti di vi spostano e selezionano, senza il mouse.
tip-zoom = Premi { $keys } per ingrandire il pannello a tutto il tab, e di nuovo per rimetterlo a posto.
tip-focus-pane = Premi { $keys }, o lo stesso con un'altra freccia, per passare la tastiera al pannello accanto.
tip-goto-tab = Premi { $keys } e i numeri seguenti per andare dritto a un tab dalla sua posizione.
tip-quick-terminal = Premi { $keys } da qualsiasi app per far scendere il terminale rapido.
tip-double-tap = Metti [plugins.quick-terminal] double-tap = "ctrl" nella config, poi premi Control due volte, da solo, per mostrare il terminale rapido da qualsiasi app.
tip-clear = Premi { $keys } per pulire lo scrollback e lo schermo, tenendo il prompt.
tip-font-size = Premi { $keys } per ingrandire il testo, in ogni finestra.

tip-links = Tieni premuto ⌘ su un link per sottolinearlo, poi fai clic per aprirlo.
tip-quick-look = Punta un percorso o un link e premi { $keys }, oppure fai un clic deciso, per vedere il file, la cartella o la pagina web senza aprirli.
tip-smart-select = Fai clic quattro volte per selezionare per intero un URL, un percorso, un indirizzo o un hash, come src/main.rs:42, oppure fai clic destro e scegli Esegui selezione intelligente; aggiungi i tuoi pattern in [plugins.links.smart-selection].
tip-pattern-links = Trasforma i numeri dei tuoi ticket in link: scrivi un pattern e il suo url in [plugins.links.hints], e ⌘-clic su PROJ-42 apre la sua pagina.
tip-show-in-finder = Fai clic destro su un percorso e scegli Mostra nel Finder per trovarne il file o la cartella.
tip-prompt-click = Fai clic nella riga di comando per spostarci il cursore, in zsh, bash e fish; selezionane una parte e premi Backspace, o scrivi, per sostituirla.
tip-copy-output = Premi { $keys } per copiare l'output dell'ultimo comando, senza il prompt; il menu contestuale copia quello di qualsiasi comando.
tip-editor-line = Imposta editor in [links] a "vscode", "cursor" o "zed", e ⌘-clic su src/main.rs:42 apre il tuo editor alla riga 42.
tip-remote-editor-line = In un pannello via ssh, ⌘-clic su src/main.rs:42 apre il file dell'host alla riga 42 in VS Code, Cursor o Zed, se editor in [links] lo nomina.
tip-connect-to-host = Premi { $keys } per connetterti a un host della tua tailnet o del tuo ~/.ssh/config in un nuovo tab: Opzione-Invio lo apre in uno split, Maiuscole-Invio in una nuova finestra.
tip-program-drag = Trascina un file fuori da yazi con il mouse, e rilascialo nel Finder o in un'altra app. Tieni premuto Maiuscole per selezionare invece il testo.
tip-program-drop = Rilascia dei file dal Finder sulla colonna centrale di yazi per copiarli o spostarli nella sua cartella. Tieni premuto Maiuscole mentre li rilasci per incollarne invece i percorsi.
tip-taildrop = Trascina dei file dal Finder su un pannello via ssh verso un host della tua tailnet e scegli Invia con Taildrop: una notifica dice a che punto è l'invio.
tip-ssh-terminfo = Imposta term in [terminal] a "xterm-lokyr" per le sottolineature ondulate e i colori a 24 bit nei programmi che leggono terminfo. Via ssh, un host deve prima avere la voce terminfo di Lokyr: con una sessione aperta, scegli Shell › Installa l'integrazione di Lokyr sull'host….
tip-ssh-shells = I comandi di zsh, bash e fish via ssh hanno i loro segni, e i salti tra i loro prompt, quando il loro host ha l'integrazione di Lokyr: con una sessione aperta, scegli Shell › Installa l'integrazione di Lokyr sull'host….
tip-ssh-remove = Per togliere l'integrazione di Lokyr da un host, scegli Shell › Rimuovi l'integrazione di Lokyr dall'host… con una sessione aperta lì: le tue righe nei suoi file di avvio restano come erano.
tip-block-header = Sei risalito in un output lungo? Il prompt del comando resta in cima al pannello: fai clic per tornare al comando.
tip-block-copy = Fai clic destro sull'output di un comando e apri Blocco per copiare il comando, il suo output o entrambi, o per selezionarne l'output o tutto il blocco. Lo stesso menu si apre col clic destro sulle righe fissate in cima.
tip-block-details = Fai clic destro sull'output di un comando e scegli Blocco › Dettagli del blocco per vederne lo stato d'uscita, l'ora d'inizio, la durata e la cartella in cui è stato eseguito.
tip-select-block = Fai clic sul blocco di un comando, o premi { $keys } per l'ultimo, per selezionarlo: ↑ e ↓ passano agli altri, { $also } lo copia ed Esc termina la selezione.
tip-block-rerun = Fai clic destro sull'output di un comando e scegli Blocco › Esegui di nuovo il comando per eseguirlo un'altra volta al prompt.
tip-block-spacing = Vuoi più spazio fra i comandi? Imposta spacing = true in [plugins.blocks] per una riga vuota prima di ogni prompt.
tip-tab-drag = Trascina un tab fuori dalla barra per una finestra tutta sua, o su un pannello per affiancarlo.
tip-tab-menu = Fai clic destro su un tab per dargli un colore, o doppio clic per rinominarlo.
tip-pin-tab = Fai clic destro su un tab e scegli Fissa tab per tenerlo stretto all'inizio della barra. Né { $keys } né Chiudi gli altri tab lo chiudono.
tip-tab-groups = Fai clic destro su un tab e scegli Nuovo gruppo con il tab per raccogliere i tab sotto un nome e un colore. Fai clic sulla pillola del gruppo per comprimerlo, o trascina un tab subito dopo per metterlo dentro.
tip-restore-scrollback = Imposta restore-windows = "always" e restore-scrollback = true nella sezione [app] della config: le finestre si riaprono come le hai lasciate, e ogni pane mostra ciò che mostrava quando sei uscito, comandi compresi.
tip-hints = Premi { $keys } per etichettare link, percorsi e hash sullo schermo, poi scrivi un'etichetta per aprirlo; in maiuscolo lo copi.
tip-themes = Vista › Scegli tema… mostra in anteprima ogni tema mentre scorri l'elenco.
tip-themes-folder = Metti un tema .toml o .itermcolors nella cartella che Vista › Apri la cartella dei temi mostra nel Finder, e Scegli tema… lo elenca.
tip-new-theme = Nuovo… nella pagina Temi crea un tema con tutte le chiavi di quelli di Lokyr; Vista › Nuovo tema dall'attuale… uno dal tema in uso, e il menu contestuale di una scheda duplica qualsiasi tema.
tip-import-themes = Vista › Importa temi…, o Importa… nella pagina Temi, copia i temi .itermcolors e .toml nella tua cartella dei temi, anche più di uno alla volta.
tip-rename-theme = Rinomina… nel menu contestuale di un tuo tema, nella pagina Temi, rinomina il suo file e scrive il nuovo nome ovunque la configurazione o un altro tema lo usi.
tip-long-command = Un comando lungo ti avvisa quando finisce mentre Lokyr è in secondo piano: [notifications] long-command nel config dice quanto lungo.
tip-look-up = Fai clic destro su una parola per cercarla nel dizionario, sul web o nelle pagine di man.
tip-services = Nel Finder, fai clic destro su una cartella e scegli Servizi › Nuovo tab Lokyr qui per un terminale lì.
tip-shortcuts = L'app Comandi Rapidi ha le azioni di Lokyr: apri una finestra o un tab che esegue un comando, passa a una sessione o leggi il testo di un terminale, da un comando rapido o da Spotlight.
tip-applescript = Gli script possono guidare Lokyr: osascript -e 'tell application "Lokyr" to create window in folder "~" with command "ls"' apre una finestra che esegue ls.
tip-itermcolors = Fai doppio clic su un file .itermcolors, o trascinalo sull'icona di Lokyr nel Dock, per installarne il tema.
tip-float = Finestra › Sempre in primo piano tiene la finestra sopra quelle di ogni altra app.
tip-sessions = Finestra › Sessioni › Nuova sessione apre una sessione a sé, una finestra con una nuova shell, e nasconde le altre finestre, con i loro programmi in esecuzione, finché non torni indietro.
tip-layouts = Finestra › Sessioni › Salva sessione come layout… salva finestre, tab e split in un file; aggiungi un comando a un pane lì, e il selettore apre il layout come nuova sessione che lo esegue.
tip-session-switcher = Premi { $keys } per passare a una sessione o aprirne una nella cartella di un progetto: aggiungi folders = ["~/src/*"] a una sezione [sessions] della config per elencare i tuoi progetti.
tip-last-session = Premi { $keys } per passare alla sessione che usavi prima, con le sue finestre dove le avevi lasciate.
tip-floating = Premi { $keys } per un pannello che fluttua sopra il tab, per esempio una shell di appoggio; trascinane il titolo per spostarlo, e premi { $also } per nasconderlo e mostrarlo di nuovo.
tip-read-only = Fai clic destro su un pannello e scegli Sola lettura, per esempio per un log che segui, e il suo programma non riceve più i tuoi tasti né ciò che incolli; un lucchetto lo segna, e di nuovo Sola lettura ti fa scrivere ancora.
tip-annotate = Seleziona del testo, fai clic destro e scegli Annota… per aggiungere una nota, per esempio perché una riga di un log conta: una linea punteggiata segna il testo, e la nota compare quando il puntatore si ferma sopra.
tip-popup = Associa un tasto a `pane.popup` con un comando, per esempio lazygit, per eseguirlo in un popup sopra il tab che si chiude quando il comando finisce.
tip-tmux = Esegui tmux -CC, per esempio `tmux -CC new -A -s work`, e le finestre di tmux si aprono come tab di una finestra a sé, i suoi pannelli come split, dove una nuova tab, uno split o una chiusura agiscono in tmux; premi Esc nel pannello dove l'hai eseguito per staccarti.
tip-tmux-quit = Esci da Lokyr mentre tmux -CC è in esecuzione e la sessione di tmux continua: quando Lokyr riapre le tue finestre, la ricollega nel suo pannello; Shell › tmux › Mostra il gateway porta in primo piano quel pannello.
tip-broadcast = Premi { $keys } per scrivere in tutti i pannelli del tab insieme, o { $also } per tutti quelli della finestra, per esempio lo stesso comando su più server; un anello rosso segna ogni pannello, e gli stessi tasti la fermano.
tip-smooth-scroll = Imposta smooth-scroll = true in [window] nella config, e il trackpad scorre il testo a pixel, continuando a scivolare quando alzi le dita; anche lo scatto della rotella del mouse scivola.
tip-animations = I pannelli degli split scorrono al loro posto, e i pannelli flottanti e i popup entrano ed escono in dissolvenza. Imposta animations = false in [window] nella config, e compaiono e scompaiono subito, come allora la barra dei tab, la barra di ricerca e gli avvisi.
tip-press-and-hold = Imposta press-and-hold = false in [keyboard] nella config, e una lettera tenuta premuta si ripete, come vogliono h, j, k e l di vim, invece di mostrarne gli accenti.
tip-cursor-guide = Premi { $keys }, o Vista › Mostra la guida del cursore, per una banda sulla riga del cursore che mostra dov'è.
tip-cursor-trail = Imposta trail = true in [cursor] nella config, e il cursore lascia una scia che svanisce quando salta, per esempio da un paragrafo all'altro in vim.
tip-background-image = Nella finestra delle impostazioni, sezione Finestra, il pulsante della cartella di background-image sceglie una foto da mostrare dietro il testo, e il cursore di background-image-opacity dice quanta se ne vede.
tip-list-fonts = Esegui lokyr +list-fonts --monospace per vedere una riga di testo in ogni font a larghezza fissa che hai, poi scrivi il nome di quello che ti piace come family sotto [font] nella configurazione.
tip-password-lock = A una richiesta di password, come quella di sudo, il cursore mostra un lucchetto: ciò che scrivi resta nascosto, e le altre app non leggono i tuoi tasti finché la richiesta non è finita.
tip-transparency = Premi { $keys }, o Vista › Usa la trasparenza, per mostrare opaca una finestra traslucida mentre leggi, e di nuovo per vederci attraverso; la config resta com'è.
tip-sleip = I plugin vengono dal registro: `sleip search` li elenca, e `sleip add` ne installa uno.
tip-settings-window = Lokyr › Apri la finestra delle impostazioni mostra ogni impostazione per sezione, anche quelle dei plugin, con cosa fa, e la cambia nel tuo file di configurazione, commenti compresi.
tip-settings-keys = Nella pagina Tasti della finestra delle impostazioni, scrivi nel filtro per trovare una scorciatoia, fai clic sui suoi tasti e premi quelli nuovi, o Aggiungi una scorciatoia tua: ci sono tutte quelle predefinite, e Ripristina ne rimette una.
tip-settings-themes = La pagina Temi della finestra delle impostazioni mostra ogni tema con un'anteprima dei suoi colori: un clic lo usa.
tip-theme-editor = Editor, nella pagina Temi della finestra delle impostazioni, mostra ogni colore di un tema e da dove viene, e modifica i tuoi: fai clic sulla riga di un colore per scriverne il valore, o sul suo campione per sceglierlo nel pannello dei colori. Modifica, nel menu contestuale della scheda di un tema, mostra quel tema lì.
tip-theme-editor-online = Crea un tema nel browser su lokyr.dev/theme-editor: parti da uno qualsiasi dei temi di Lokyr, cambiane i colori, poi scaricalo e scegli Vista › Importa temi….
tip-settings-search = Nella finestra delle impostazioni, scrivi nel campo di ricerca in cima alla barra laterale per trovare un'impostazione per nome, per cosa fa o per i tasti di una scorciatoia.
tip-settings-plugin-on = Attiva o disattiva un plugin incluso, come Blocks, con l'interruttore Attivo in cima alla sua sezione nelle Impostazioni.
tip-plugins = Lokyr › Plugin… elenca ogni plugin, il suo stato e cosa può fare, lo disattiva, lo aggiorna o lo rimuove, e installa quelli del registro.

tip-plugin-keys = Premi { $keys } per «{ $title }», un comando di un plugin installato.
tip-plugin-palette = «{ $title }», un comando di un plugin installato, si esegue dalla palette dei comandi: premi { $keys } e scrivine il nome.
