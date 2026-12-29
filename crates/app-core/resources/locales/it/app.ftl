# The app's texts, in Italian.

command-window-new = Nuova finestra
command-window-close = Chiudi finestra
command-window-set-title = Imposta titolo…
command-window-new-session = Nuova sessione
command-window-switch-to-last-session = Passa all'ultima sessione
command-window-rename-session = Rinomina sessione…
command-window-close-session = Chiudi sessione
command-window-switch-session = Passa alla sessione
command-window-save-layout = Salva sessione come layout…
command-window-open-layout = Apri layout
command-window-broadcast-off = Non trasmettere l'input
command-window-broadcast-to-tab = Trasmetti l'input ai pannelli del tab
command-window-broadcast-to-window = Trasmetti l'input ai pannelli della finestra
command-pane-leave-broadcast = Esci dalla trasmissione
command-pane-join-broadcast = Unisciti alla trasmissione
command-window-detach-tmux = Scollega tmux
command-window-show-tmux-gateway = Mostra il gateway di tmux
command-pane-toggle-read-only = Sola lettura
command-pane-annotate = Annota…
command-pane-edit-annotation = Modifica annotazione…
command-pane-remove-annotation = Rimuovi annotazione
command-history-forget = Dimentica comando
command-history-clear = Cancella cronologia dei comandi…
command-pane-take-suggestion = Accetta suggerimento
command-pane-take-suggestion-word = Accetta la parola successiva del suggerimento
command-pane-hide-suggestion = Nascondi suggerimento
command-pane-new-floating = Nuovo pannello flottante
command-pane-toggle-floating = Mostra o nascondi i pannelli flottanti
command-pane-float = Rendi flottante il pannello
command-pane-move-into-splits = Sposta il pannello nelle divisioni
command-pane-popup = Apri popup
command-pane-install-host-integration = Installa l'integrazione di Lokyr sull'host…
command-pane-remove-host-integration = Rimuovi l'integrazione di Lokyr dall'host…
command-window-goto = Vai alla finestra
command-window-next-agent = Vai al prossimo agente
command-window-next = Passa alla finestra successiva
command-window-previous = Passa alla finestra precedente
command-window-toggle-float-on-top = Sempre in primo piano
command-window-toggle-cursor-guide = Mostra la guida del cursore
command-window-toggle-opacity = Usa la trasparenza
command-app-about = Informazioni su Lokyr
command-app-quit = Esci da Lokyr
command-app-check-for-updates = Controlla aggiornamenti…
command-app-settings = Impostazioni…
command-app-report-issue = Segnala un problema…
command-app-secure-keyboard-entry = Immissione protetta da tastiera
command-app-make-default-terminal = Rendi Lokyr il terminale predefinito
command-app-install-command-line-tools = Installa gli strumenti da riga di comando…
command-app-install-claude-code-integration = Installa l'integrazione con Claude Code…
command-app-performance = Mostra prestazioni
command-app-open-themes-folder = Apri la cartella dei temi
command-app-new-theme = Nuovo tema dall'attuale…
command-app-import-themes = Importa temi…
command-app-settings-window = Apri la finestra delle impostazioni
performance-measuring = Misurazione…
performance-frames = { $rate } FPS
performance-cpu = CPU { $median } ms, al più { $longest }
performance-wait = Attesa dello schermo { $median } ms, al più { $longest }
performance-gpu = GPU { $mean } ms, al più { $longest }
performance-wakeups = { $wakeups } risvegli/s, { $idle } dall'inattività
performance-memory = Memoria { $memory } MB
performance-output = Output { $output } MB/s
command-appearance-system = Aspetto automatico
command-appearance-light = Aspetto chiaro
command-appearance-dark = Aspetto scuro
command-pane-look-up = Cerca info
command-pane-man-page = Apri pagina man
command-pane-man-search = Cerca nell'indice delle pagine man
command-pane-search-web = Cerca sul web

# The notice of a plugin that a fault stopped, by its name.
plugin-stopped = Il plugin { $name } si è fermato, e le sue viste restano com'erano, senza rispondere ai clic: { $fault }
plugin-capability-withheld = Il plugin { $name } chiede { $capability }, che nessun plugin ha ancora: funziona senza.
plugin-capability-first-party = Il plugin { $name } chiede { $capability }, che hanno solo i plugin di Lokyr: funziona senza.
plugin-not-loaded = Il plugin { $name } non si carica: { $why }
plugin-other-api = Il plugin { $name } usa l'API dei plugin { $api }, e questo Lokyr ha la { $version }: non si carica finché non si aggiorna il plugin o Lokyr.
plugins-lock-unread = I plugin installati non si caricano, perché plugins.lock non si legge: { $error }

# The question of the capabilities of a plugin that activates, which the user
# allows or not: a line of each capability, what it allows and its risk.
consent-message = Consentire a { $name } di usare queste capability?
consent-detail = Lokyr lo chiede una volta sola: la risposta resta in permissions.toml, accanto al file di configurazione, dove si può cambiare.
consent-allow = Consenti
consent-refuse = Non consentire
consent-line = • { $what }: { $risk }
consent-risk-very-high = rischio molto alto
consent-risk-high = rischio alto
consent-risk-medium = rischio medio
consent-risk-low = rischio basso
consent-capability-terminal-read = leggere il testo dello schermo e dello scrollback, e la selezione
consent-capability-pty-write = scrivere nei programmi dei pannelli, come nella shell
consent-capability-clipboard-read = leggere gli appunti
consent-capability-clipboard-write = scrivere negli appunti
consent-capability-notifications = mostrare notifiche
consent-capability-open = aprire pagine web e file con le loro app
consent-capability-process-spawn = avviare programmi
consent-capability-net = connettersi a { $parameter }
consent-capability-fs-read = leggere { $parameter } e quello che contiene
consent-capability-fs-write = scrivere in { $parameter } e in quello che contiene
consent-capability-global-hotkey = prendere tasti in ogni app, e far scorrere finestre rapide sopra di esse
consent-capability-env-read = leggere la variabile d'ambiente { $parameter }
consent-capability-env-read-any = leggere tutte le variabili d'ambiente
consent-capability-input-read = vedere i tasti premuti prima dei programmi
consent-capability-history-read = leggere i comandi eseguiti dalla shell, ora e in precedenza, e il loro output
consent-capability-process-read = vedere i programmi dei pannelli, le loro righe di comando e cartelle
consent-capability-user-commands = eseguire qualsiasi comando come faresti tu, anche scrivere nella shell
consent-capability-workspace-write = aprire, chiudere e spostare finestre, tab e pannelli, e uscire dall'app
consent-capability-pane-view = scorrere e selezionare nei pannelli, cancellarli, e cambiare titoli e colori dei tab
consent-capability-decorate = disegnare sopra il testo dei pannelli
consent-capability-pointer-read = vedere dove si trova il puntatore sui pannelli
consent-capability-keep-awake = tenere svegli il Mac e lo schermo, il che impedisce il blocco dello schermo e consuma la batteria
consent-capability-tailnet-read = vedere gli host della tua rete Tailscale, i loro nomi, indirizzi e sistemi, e quali sono online
consent-capability-appearance-write = mostrare in anteprima temi e famiglie di font, e indicare quelli scelti nel file di configurazione
consent-capability-packages = installare, aggiornare e rimuovere plugin, che eseguono codice proprio
consent-capability-automation = rispondere alle richieste di script e comandi rapidi di altre app, che eseguono comandi e leggono il testo dei pannelli
consent-capability-replaces = spegnere il plugin { $parameter } mentre è attivo, perché entrambi si mostrano nello stesso punto
permissions-unread = Le decisioni sulle capability dei plugin non si leggono, e nessuna si applica: { $error }

# The credits of the About panel, under the version and the copyright: the
# license, and the links to the source code and to the licenses' notices of
# the software that Lokyr includes.
about-site = lokyr.dev
about-license = Distribuito con licenza MIT.
about-repository = Codice sorgente su GitHub
about-licenses = Licenze del software incluso

menu-shell = Shell
menu-edit = Composizione
menu-view = Vista
menu-window = Finestra
menu-help = Aiuto
menu-hide = Nascondi Lokyr
menu-hide-others = Nascondi altre
menu-show-all = Mostra tutte
menu-minimize = Contrai
menu-zoom = Zoom
menu-bring-all-to-front = Porta tutto in primo piano
menu-emoji-symbols = Emoji e simboli
menu-appearance = Aspetto
menu-sessions = Sessioni
menu-broadcast = Trasmetti input
menu-broadcast-off = Disattivato
menu-broadcast-tab = Ai pannelli del tab
menu-broadcast-window = Ai pannelli della finestra
menu-tmux = tmux
menu-tmux-detach = Scollega
menu-tmux-gateway = Mostra il gateway
menu-appearance-system = Automatico
menu-appearance-light = Chiaro
menu-appearance-dark = Scuro
title-buttons-more = Altro
save-panel-message = { $name } salva questo file.
folder-panel-message = { $name } chiede una cartella.
folder-panel-message-settings = Scegli una cartella.
file-panel-message = { $name } chiede un file.
file-panel-message-settings = Scegli un file.
save-failed = Impossibile salvare { $path }: { $error }
menu-look-up = Cerca info su “{ $word }”
# Il menu contestuale di un campo di testo.
field-menu-cut = Taglia
field-menu-copy = Copia
field-menu-paste = Incolla
field-menu-select-all = Seleziona tutto
menu-man-page = Apri la pagina man per “{ $page }”
menu-man-search = Cerca “{ $words }” nell'indice delle pagine man
menu-search-web = Cerca “{ $text }” sul web

clipboard-read-message = Un programma in questa finestra vuole leggere gli appunti.
clipboard-read-detail = Riceverebbe il testo che hai copiato per ultimo, che può contenere una password. Consentilo solo se ti fidi del programma e del computer su cui gira.
clipboard-read-deny = Non consentire
clipboard-read-allow = Consenti

paste-lines-message = { $lines ->
    [one] Incollare una riga con il suo a capo?
   *[other] Incollare { $lines } righe?
}
paste-lines-detail = Il programma in questa finestra riceve il testo incollato come se fosse digitato: ogni a capo gli arriva come Invio, che può eseguire un comando.
paste-lines-paste = Incolla
paste-lines-one-line = Incolla su una riga
paste-lines-cancel = Annulla
paste-lines-dont-ask = Non chiedere più

close-running-message = Chiudere questa finestra?
close-running-detail = In questa finestra è in esecuzione { $program }: chiuderla lo termina.
close-running-close = Chiudi
close-running-cancel = Annulla
close-tab-running-message = Chiudere questo tab?
close-tab-running-detail = In questo tab è in esecuzione { $program }: chiuderlo lo termina.
close-pane-running-message = Chiudere questo pannello?
close-pane-running-detail = In questo pannello è in esecuzione { $program }: chiuderlo lo termina.

set-title-message = Il titolo della finestra
set-title-detail = Lascialo vuoto per quello della finestra: il titolo del programma, o la sua cartella, poi il programma in esecuzione.
set-title-set = Imposta
set-title-cancel = Annulla

# The question of an annotation's note, which a field holds, and its
# buttons, the default one first: Annotate of a new one, Save of one that
# is there.
annotate-message = Annota «{ $text }»
annotate-detail = La nota appare quando il puntatore resta sul testo. Lasciala vuota per togliere l'annotazione.
annotate-add = Annota
annotate-save = Salva
annotate-cancel = Annulla
rename-session-message = Il nome della sessione
rename-session-detail = Compare nella barra del titolo delle finestre della sessione, accanto al loro numero. Lascialo vuoto per non darne.
rename-session-rename = Rinomina
rename-session-cancel = Annulla
close-session-message = Chiudere questa sessione?
close-session-detail = Le sue finestre si chiudono, e { $program }, in esecuzione in una di esse, termina.
close-session-close = Chiudi
close-session-cancel = Annulla
save-layout-message = Salva la sessione come layout
save-layout-detail = Finestre, tab, split e cartelle vanno in un file con questo nome nella cartella dei layout, che il selettore delle sessioni elenca.
save-layout-save = Salva
save-layout-cancel = Annulla
replace-layout-message = Sostituire il layout “{ $name }”?
replace-layout-detail = Esiste già un layout con questo nome: salvare lo sostituisce, compresi i comandi che vi hai aggiunto.
replace-layout-replace = Sostituisci
replace-layout-cancel = Annulla
ask-text-ok = OK
ask-text-cancel = Annulla
ask-plugin = Lo chiede il plugin { $plugin }.

settings-failed-message = Lokyr non riesce ad aprire il file di configurazione
settings-no-home = Senza una cartella home non c'è un file di configurazione: valgono i valori predefiniti.
themes-folder-failed-message = Lokyr non riesce ad aprire la cartella dei temi
plugin-enabled-failed-message = Lokyr non riesce ad attivare o disattivare il plugin
setting-write-failed-message = Lokyr non riesce a scrivere l'impostazione nel file di configurazione
settings-tab-title = Impostazioni
settings-tab-empty = Ancora nessuna pagina: i plugin di Lokyr aggiungono le loro.
suggestion-forget = Dimentica questo comando
suggestion-turn-off = Disattiva suggerimenti
clear-history-message = Cancellare la cronologia dei comandi?
clear-history-detail = Lokyr dimentica i comandi che ha conservato per suggerirli di nuovo, e non si possono recuperare. La cronologia che la shell tiene in un suo file resta com'è, e Lokyr continua a leggerla.
clear-history-clear = Cancella
clear-history-cancel = Annulla
command-history-unwritten = Impossibile scrivere la cronologia dei comandi: { $error }.
quit-running-message = Uscire da Lokyr?
quit-running-detail = { $windows ->
    [one] In una finestra è in esecuzione { $programs }: uscire lo termina.
   *[other] In { $windows } finestre sono in esecuzione dei programmi: { $programs }. Uscire li termina.
}
quit-running-quit = Esci
quit-running-cancel = Annulla
program-unknown = un programma

open-url-message = Aprire questo link?
open-file-message = Aprire questo file?
open-open = Apri
open-reveal = Mostra nel Finder
open-cancel = Annulla
open-url-dont-ask = Non chiedere più per i link
open-file-dont-ask = Non chiedere più per i file

notice-config = Il file di configurazione non si applica
notice-font = Manca un font
notice-global-keys = Un tasto globale non funziona
notice-double-taps = Un doppio tocco non funziona
notice-term = Il tipo di terminale è sconosciuto
notice-theme = Un tema non si applica
notice-background-image = L'immagine di sfondo non si vede
notice-keys = Scorciatoie scritte due volte
notice-triggers = Un trigger è ignorato
notice-plugin-config = La sezione di un plugin nella configurazione non si applica
notice-kept-windows = Le finestre dell'ultima sessione non si riaprono
notice-permissions = I permessi dei plugin non si leggono
notice-installed-plugins = I plugin installati non si caricano
notice-failed = Un comando non è riuscito
notice-fault = Un plugin si è fermato
notice-plugin-failed = { $plugin }
notice-plugin-fault = { $plugin } si è fermato
notice-repeated = { $title } · { $times } volte
notice-copy = Copia i dettagli
notice-plugin-titled = { $plugin } — { $title }
notice-close = Chiudi
notice-more = Mostra tutto

# What an accessibility client, as VoiceOver, calls a pane, and one that
# takes its window's broadcast of the typed input.
access-pane = Terminale
access-pane-broadcast = Terminale, input trasmesso
access-pane-read-only = Terminale, sola lettura
access-pane-tmux = Terminale, { $title }
access-suggestion = Suggerimento: { $line }
access-suggestion-keys = Suggerimento: { $line }. Premi { $keys } per accettarlo.

tmux-attaching = tmux: collegamento…
tmux-attached = tmux: sessione { $session } collegata
tmux-detaching = tmux: scollegamento…
tmux-detach = Scollega
tmux-end = Termina la modalità di controllo
tmux-line-refused = tmux { $version } è precedente alla 3.2, che serve a Lokyr; la sua sessione continua in tmux
tmux-line-refused-unknown = questo tmux è precedente alla 3.2, che serve a Lokyr; la sua sessione continua in tmux
tmux-line-detached = tmux: sessione { $session } scollegata; i suoi programmi continuano in tmux
tmux-line-detached-none = tmux: scollegato; i programmi continuano in tmux
tmux-line-ended-here = tmux: modalità di controllo terminata da Lokyr; il client di tmux è ancora in esecuzione
tmux-line-ended = tmux: sessione { $session } scollegata o terminata
tmux-line-ended-none = tmux: modalità di controllo terminata
tmux-line-off = tmux: integrazione spenta, la sua sessione continua in tmux; per accenderla imposta [terminal] tmux-integration = true
tmux-floats-not = Una scheda delle finestre di tmux mostra solo i pannelli di tmux: non accoglie pannelli flottanti né popup.
tmux-floats-not-split = I pannelli di tmux restano split: tmux non ha pannelli flottanti.
tmux-keeps = Le schede e i pannelli di tmux si spostano solo nella finestra di tmux, e altre schede e pannelli non possono entrarvi.

theme-install-message = Installare il tema «{ $name }»?
theme-install-detail = Lokyr lo copia nella sua cartella dei temi, { $folder }, dove la sezione [theme] della configurazione può nominarlo.
theme-install-replace = Un tema con questo nome c'è già, e questo lo sostituisce.
theme-install-use = Installa e usa
theme-install-only = Installa
theme-install-cancel = Annulla
theme-install-variant = { $variant ->
    [light] È un tema chiaro: Lokyr lo usa con l'aspetto chiaro, che ora non è attivo.
   *[dark] È un tema scuro: Lokyr lo usa con l'aspetto scuro, che ora non è attivo.
}
theme-install-switch = { $variant ->
    [light] Passa Lokyr all'aspetto chiaro
   *[dark] Passa Lokyr all'aspetto scuro
}
theme-install-failed = Il tema non si può installare.
theme-install-no-folder = Lokyr non ha una cartella della configurazione che tenga i suoi temi.
theme-install-not-copied = Non si può copiare in { $folder }: { $error }
theme-lacks = «{ $name }» estende il tema «{ $base }», che Lokyr non ha: importa anche il file di quel tema, perché senza «{ $name }» non si può usare.
theme-unusable = «{ $name }» non si può usare: { $error }

new-theme-message = Nuovo tema da «{ $name }»
new-theme-detail = Il suo nome, con cui la sezione [theme] della configurazione lo nomina. Lokyr scrive tutti i colori del tema in { $folder }, lo usa e lo apre nel tuo editor.
new-theme-detail-used = Il suo nome, con cui la sezione [theme] della configurazione lo nomina. Lokyr scrive tutti i colori del tema in { $folder } e lo usa.
new-theme-name = { $name } copia
new-theme-fresh-message = { $variant ->
    [light] Nuovo tema chiaro
   *[dark] Nuovo tema scuro
}
new-theme-fresh-name = { $variant ->
    [light] Nuovo tema chiaro
   *[dark] Nuovo tema scuro
}
new-theme-create = Crea
new-theme-cancel = Annulla
new-theme-not-a-name = «{ $name }» non può essere il nome di un tema: un nome non è vuoto, non contiene / né \ e non inizia con un punto.
new-theme-taken = Un tema di nome «{ $name }» c'è già: scegline un altro.
new-theme-failed = Il nuovo tema non si può creare.
convert-theme-message = Convertire «{ $name }» nel formato di Lokyr?
convert-theme-detail = Per modificarlo, Lokyr scrive i suoi colori come un tema del proprio formato, con lo stesso nome, in { $folder }, e sposta il suo file .itermcolors nel Cestino, da cui puoi ripristinarlo.
convert-theme-detail-both = Il suo file contiene anche «{ $other }», dell'altro aspetto: per modificarli, Lokyr li scrive ciascuno come un tema del proprio formato, con gli stessi nomi, in { $folder }, e sposta il file .itermcolors nel Cestino, da cui puoi ripristinarlo.
convert-theme-no-file = Nessun file .itermcolors di { $folder } contiene «{ $name }».
convert-theme-convert = Converti
convert-theme-cancel = Annulla
convert-theme-failed = Il tema non si può convertire.
rename-theme-message = Rinomina «{ $name }»
rename-theme-detail = Il suo file in { $folder } prende il nuovo nome, e così ciò che nomina il tema: la tua configurazione e i tuoi temi che lo estendono.
rename-theme-detail-both = Il suo file in { $folder } contiene anche «{ $other }»: scrivi il nome senza (Light) o (Dark), che Lokyr aggiunge a ciascuno. Ciò che nomina i due temi prende i nuovi nomi: la tua configurazione e i tuoi temi che li estendono.
rename-theme-rename = Rinomina
rename-theme-cancel = Annulla
rename-theme-no-file = Nessun file di { $folder } contiene «{ $name }».
rename-theme-failed = Il tema non si può rinominare.
theme-value-failed = Il colore del tema non si può scrivere.

import-themes-panel = Scegli i temi da importare, .itermcolors o .toml: Lokyr li copia così come sono nella sua cartella dei temi.
import-themes-taken-message = { $count ->
    [one] Sostituire il tema che c'è già?
   *[other] Sostituire i { $count } temi che ci sono già?
}
import-themes-taken-detail = La cartella dei temi, { $folder }, contiene file con questi nomi: { $names }.
import-themes-replace = Sostituisci
import-themes-skip = Salta
import-themes-failed = { $count ->
    [one] Un file non è stato importato.
   *[other] { $count } file non sono stati importati.
}
import-themes-done = { $count ->
    [one] Un tema importato
   *[other] { $count } temi importati
}
import-themes-done-detail = { $names }: nella cartella dei temi, { $folder }, e nella pagina Temi.
import-themes-not-imported = Non importati:

command-succeeded = Riuscito dopo { $took }
command-failed = Fallito con stato { $status } dopo { $took }
command-ended = Terminato dopo { $took }
command-took-seconds = { $seconds } s
command-took-minutes = { $minutes } min { $seconds } s
command-took-hours = { $hours } h { $minutes } min

agent-waiting = { $agent } ti aspetta
agent-done = { $agent } ha finito
agent-failed = { $agent } si è fermato per un errore
agent-told = { $agent }: { $message }
agent-failed-told = { $agent } si è fermato per un errore: { $message }
agent-permission = { $agent } ti chiede un permesso
agent-question = { $agent } ha una domanda per te
agent-auth = { $agent } ti chiede di accedere

claude-code-ask = Aggiungere gli hook di Lokyr a { $path }?
claude-code-ask-detail = Claude Code dirà a Lokyr con esattezza quando lavora, ti aspetta, ha finito o si ferma per un errore, mentre gira in Lokyr; in un altro terminale non fanno nulla. Il resto del file resta com'è, e una sua copia resta accanto, come settings.json.lokyr-backup.
claude-code-add = Aggiungi hook
claude-code-skip = Salta
claude-code-unreadable = { $path } non è un file di impostazioni di Claude Code che Lokyr sappia leggere
claude-code-failed = Lokyr non è riuscito a scrivere { $path }
claude-code-added-message = L'integrazione con Claude Code è installata
claude-code-added-detail = Le sessioni di Claude Code avviate da ora diranno a Lokyr il loro stato, con gli hook in:
    { $places }
claude-code-none-message = Nessuna impostazione modificata
claude-code-none-detail = Le impostazioni di Claude Code hanno già gli hook di Lokyr, oppure le hai saltate.

script-downloaded-message = “{ $name }” è stato scaricato da internet.
script-downloaded-detail = Eseguire uno script scaricato da internet può danneggiare il Mac. Eseguilo solo se ti fidi della sua provenienza.
script-downloaded-run = Esegui
script-downloaded-cancel = Annulla

tools-reason = Lokyr vuole collegare lokyr e sleip in { $folder }.
tools-linked-message = Gli strumenti da riga di comando sono installati
tools-linked-detail = Gli altri terminali e gli script ora eseguono lokyr e sleip, collegati in { $value }.
tools-there-message = Gli strumenti da riga di comando sono già installati
tools-there-detail = lokyr e sleip in { $value } sono quelli di questo Lokyr.
tools-replace-message = Sostituire quello che c'è in { $folder }?
tools-replace-link = { $path } è un collegamento a { $target }.
tools-replace-file = { $path } è un file di un altro programma.
tools-replace-replace = Sostituisci
tools-replace-cancel = Annulla
tools-folder-message = { $value } è una cartella
tools-folder-detail = Lokyr la lascia com'è: spostala, poi installa di nuovo gli strumenti da riga di comando.
tools-missing-message = Gli strumenti da riga di comando non sono accanto a Lokyr
tools-missing-detail = { $value } non c'è, come quando Lokyr gira fuori dal suo bundle.
tools-temporary-message = Prima sposta Lokyr nella cartella Applicazioni
tools-temporary-detail = Lokyr è aperto dalla sua immagine disco, o da una copia che macOS tiene da parte finché non viene spostato: i collegamenti non porterebbero più a nulla quando sparisce. Sposta Lokyr nella cartella Applicazioni, aprilo da lì, poi installa gli strumenti da riga di comando.
tools-failed-message = Non è stato possibile installare gli strumenti da riga di comando
tools-failed-detail = { $value }

ssh-install-ask = Installare l'integrazione di Lokyr sull'host di questa sessione ssh?
ssh-install-ask-detail = Mette sull'host la voce terminfo di Lokyr, così i programmi lì sanno cosa fa il terminale, e l'integrazione con la shell di zsh, bash e fish, così i tuoi comandi lì hanno i loro segni: una riga nei file di avvio di zsh e bash la carica, e fish legge un file suo. Lokyr esegue questo comando: una volta per il nome dell'host, poi per collegarsi e installare, senza terminale e senza inoltrare nulla. ssh può chiedere quello che chiede a un login.
ssh-install-ask-folder = in { $folder }
ssh-install-ask-keys = Non viene eseguito nulla finché non premi Invio. Esc annulla.
ssh-install-too-long = Il comando è lungo { $length } caratteri, troppo per mostrarlo intero qui: non è stato eseguito nulla. Da una shell, lokyr +ssh-install -- con gli argomenti che dai a ssh installa l'integrazione.
ssh-install-no-room = Il comando non entra in una finestra di { $columns } colonne e { $rows } righe, quindi non si può mostrare intero: non è stato eseguito nulla. Prova con una finestra più grande. Oppure, da una shell, lokyr +ssh-install -- con gli argomenti che dai a ssh installa l'integrazione.
ssh-install-no-terminal = lokyr: +ssh-install --ask chiede in un terminale, e il suo output non lo è, o non dice le sue dimensioni: non è stato eseguito nulla
ssh-install-title = Installa l'integrazione di Lokyr sull'host
ssh-install-no-program = lokyr: { $program } non è il file di un programma
ssh-install-no-session = lokyr: questi non sono gli argomenti di una sessione ssh verso un host
ssh-install-installing = Installazione dell'integrazione di Lokyr su { $host }
ssh-install-up-to-date = Niente da fare: Lokyr ricorda che { $host } ha la sua integrazione.
ssh-install-again = Per installarla di nuovo, togli la riga dell'host da { $path }
ssh-install-installed = Installata: { $host } ha la voce di xterm-lokyr.
ssh-install-there-already = { $host } non può compilare la voce e ne ha già una, lasciata com'è.
ssh-install-failed = La voce terminfo non è installata: { $host } non può riceverla, perché manca tic o una tua cartella in cui scriverla.
ssh-install-not-run = Non installata: l'installazione su { $host } non è arrivata alla fine.
ssh-install-no-connection = Non installata: ssh non si è collegato a { $host }.
ssh-install-from-shell = Se l'ssh di questa sessione si collega dalla sua shell, esegui lì lokyr +ssh-install -- con gli argomenti che dai a ssh: si collega con l'ambiente di quella shell, come un agent che impostano i suoi file di avvio.
ssh-install-files-failed = L'integrazione di Lokyr con zsh e bash non è installata: sull'host non si può scrivere in { $folder }.
ssh-install-files-unnamed = L'integrazione di Lokyr con zsh e bash non è installata: il nome della sua cartella sull'host contiene un a capo.
ssh-install-shell-added = { $shell } carica l'integrazione di Lokyr con la shell: in { $file } è stata aggiunta una riga che la carica.
ssh-install-shell-already = { $shell } carica l'integrazione di Lokyr con la shell: { $file } ha già la sua riga.
ssh-install-shell-updated = { $shell } carica l'integrazione di Lokyr con la shell: in { $file } è stata aggiornata la riga che la carica.
ssh-install-fish-added = fish carica l'integrazione di Lokyr con la shell dal suo file, { $file }.
ssh-install-fish-theirs = { $file } non è di Lokyr, quindi l'installazione lo lascia com'è, e fish non carica l'integrazione di Lokyr con la shell. Rinominalo, poi installa di nuovo.
ssh-install-shell-unwritable = Non si può scrivere in { $file }, quindi { $shell } non carica da lì l'integrazione di Lokyr con la shell. Rendilo scrivibile, poi installa di nuovo.
ssh-install-shell-unnamed = Un file di avvio di { $shell } ha un a capo nel nome, quindi { $shell } non carica da lì l'integrazione di Lokyr con la shell.
ssh-install-no-shell = Sull'host non ci sono né zsh, né bash, né fish, quindi nessuna shell lì carica l'integrazione di Lokyr con la shell.
ssh-install-next = Le prossime sessioni verso questo host avranno TERM={ $term }. In una sessione già aperta, esegui:
ssh-install-next-ignored = ssh-hosts-ignored nomina questo host, quindi le sue prossime sessioni terranno TERM={ $term }. Per usare la voce in una sessione, esegui lì:
ssh-install-next-term = Le prossime sessioni verso questo host terranno TERM={ $term }, perché term in [terminal] non è "xterm-lokyr". Per usare la voce in una sessione, esegui lì:
ssh-install-shells-open = I comandi delle prossime sessioni verso questo host avranno i loro segni. In una sessione già aperta, riavvia la sua shell:
ssh-install-close = Premi un tasto per chiudere.
ssh-remove-ask = Rimuovere l'integrazione di Lokyr dall'host di questa sessione ssh?
ssh-remove-ask-detail = Toglie quello che un'installazione ha messo lì: la voce terminfo di Lokyr nelle tue cartelle, i file dell'integrazione con la shell, il file di fish e le righe che la caricano dai file di avvio di zsh e bash, lasciando le tue righe come erano. Lokyr esegue questo comando: una volta per il nome dell'host, poi per collegarsi e rimuovere, senza terminale e senza inoltrare nulla. ssh può chiedere quello che chiede a un login.
ssh-remove-too-long = Il comando è lungo { $length } caratteri, troppo per mostrarlo intero qui: non è stato eseguito nulla. Da una shell, lokyr +ssh-install --remove -- con gli argomenti che dai a ssh rimuove l'integrazione.
ssh-remove-no-room = Il comando non entra in una finestra di { $columns } colonne e { $rows } righe, quindi non si può mostrare intero: non è stato eseguito nulla. Prova con una finestra più grande. Oppure, da una shell, lokyr +ssh-install --remove -- con gli argomenti che dai a ssh rimuove l'integrazione.
ssh-remove-title = Rimuovi l'integrazione di Lokyr dall'host
ssh-remove-removing = Rimozione dell'integrazione di Lokyr da { $host }
ssh-remove-removed = Rimossa: su { $host } non resta nulla dell'integrazione di Lokyr.
ssh-remove-nothing = Niente da rimuovere: { $host } non ha nulla dell'integrazione di Lokyr.
ssh-remove-part = Su { $host } resta una parte dell'integrazione di Lokyr:
ssh-remove-not-run = Non rimossa: la rimozione su { $host } non è arrivata alla fine, o non vi ha trovato una home. Le sue prossime sessioni avranno TERM=xterm-256color.
ssh-remove-no-connection = Non rimossa: ssh non si è collegato a { $host }.
ssh-remove-from-shell = Se l'ssh di questa sessione si collega dalla sua shell, esegui lì lokyr +ssh-install --remove -- con gli argomenti che dai a ssh: si collega con l'ambiente di quella shell, come un agent che impostano i suoi file di avvio.
ssh-remove-entry-removed = La voce terminfo di xterm-lokyr non è più nelle tue cartelle sull'host.
ssh-remove-entry-kept = L'host ha ancora una voce di xterm-lokyr, in una cartella che la rimozione non può cambiare o non tocca, come quella del sistema.
ssh-remove-files-removed = I file dell'integrazione di Lokyr con la shell non sono più in { $folder }.
ssh-remove-files-failed = In { $folder } restano file dell'integrazione di Lokyr con la shell che non si possono rimuovere.
ssh-remove-files-unnamed = I file dell'integrazione di Lokyr con la shell restano: il nome della loro cartella sull'host contiene un a capo.
ssh-remove-shell-removed = { $file } non carica più l'integrazione di Lokyr con la shell per { $shell }: la sua riga non c'è più.
ssh-remove-shell-unwritable = Non si può scrivere in { $file }, quindi la sua riga che carica l'integrazione di Lokyr con la shell per { $shell } resta. Rendilo scrivibile, poi rimuovi di nuovo.
ssh-remove-shell-cut = Non è riuscita la scrittura di un file di avvio di { $shell }, che potrebbe essere rimasto troncato. Le sue righe, senza quella che carica l'integrazione di Lokyr con la shell, sono intere in { $file }: ridai a quel file il nome che precede il numero.
ssh-remove-shell-unnamed = Un file di avvio di { $shell } ha un a capo nel nome, quindi la sua riga resta.
ssh-remove-fish-removed = fish non carica più l'integrazione di Lokyr con la shell: { $file } non c'è più.
ssh-remove-fish-failed = Non si può rimuovere { $file }, quindi fish carica ancora l'integrazione di Lokyr con la shell.
ssh-remove-fish-unnamed = La cartella di configurazione di fish sull'host ha un a capo nel nome, quindi il suo file dell'integrazione di Lokyr con la shell resta.
ssh-remove-next = Le prossime sessioni verso questo host avranno TERM=xterm-256color. In una sessione già aperta, esegui:
ssh-remove-shells-open = Una sessione già aperta tiene l'integrazione con la shell finché la sua shell non riparte:
ssh-lacking = Questo host non ha la voce terminfo di Lokyr, quindi il TERM di questa sessione è xterm-256color.
ssh-lacking-install = Installa sull'host
ssh-lacking-ignore = Ignora questo host
ssh-lacking-gone = La sessione verso { $host } è terminata. Per installarvi l'integrazione di Lokyr, scegli { menu-shell } › { command-pane-install-host-integration } in una sessione verso l'host.
ssh-lacking-ignored = Le sessioni verso { $host } mantengono TERM=xterm-256color, e nessun avviso lo dirà più. L'impostazione ssh-hosts-ignored lo nomina.

# The menu of files dropped on a pane whose shell runs on a tailnet host.
drop-paste-paths = Incolla i percorsi
drop-taildrop = Invia con Taildrop a { $host }
# The notices of a Taildrop send: its files, as the others name them.
taildrop-files = { $count ->
    [one] { $name }
   *[other] { $count } file
}
taildrop-sending = Invio di { $files } a { $host }… { $percent } %
taildrop-stop = Ferma
taildrop-sent = Invio di { $files } a { $host } completato.
taildrop-sent-inbox = Invio di { $files } a { $host } completato. Ricevi qui sposta ciò che attende nella sua casella di Taildrop nella cartella del pannello.
taildrop-receive = Ricevi qui
taildrop-stopped = Invio di { $files } a { $host } fermato.
taildrop-failed = Impossibile inviare { $files } a { $host }: { $reason }
taildrop-no-cli = La riga di comando di Tailscale non è installata
taildrop-pane-gone = Il pannello è chiuso. Per ricevere i file, esegui `{ $line }` sull'host.
taildrop-receive-refused = Ricevi qui scrive `{ $line }` al prompt del pannello quando è vuoto, il pannello non è in sola lettura e la shell dell'host ha l'integrazione di Lokyr. Eseguilo tu sull'host.
