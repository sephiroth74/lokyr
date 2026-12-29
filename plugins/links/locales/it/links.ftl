# I titoli dei comandi del plugin, in italiano.
command-links-open = Apri link
command-links-copy = Copia indirizzo link
command-links-new-window = Nuova finestra nella cartella
command-links-new-tab = Nuovo tab nella cartella
command-links-hints = Mostra le etichette dei link
command-links-hints-action = Azione successiva delle etichette
command-links-smart-select = Esegui selezione intelligente
command-links-quick-look = Visualizzazione rapida
command-links-reveal = Mostra nel Finder

hints-placeholder = Scrivi un'etichetta

hints-action-open = Apri
hints-action-copy = Copia
hints-action-type = Scrivi
hints-action-select = Seleziona

hints-pattern-refused = L'etichetta `{ $name }` ha un pattern non valido: { $error }
hints-url-refused = L'etichetta `{ $name }` ha un URL che non si apre, `{ $url }`: si aprono solo gli URL { $schemes }
hints-alphabet-refused = L'alfabeto delle etichette `{ $alphabet }` non è fatto di lettere minuscole e cifre, ognuna una volta sola: le etichette usano quello predefinito

smart-pattern-refused = La selezione intelligente `{ $name }` ha un pattern non valido: { $error }
smart-url-refused = La selezione intelligente `{ $name }` ha un URL che non si apre, `{ $url }`: si aprono solo gli URL { $schemes }

hints-pick-failed = Impossibile usare l'etichetta `{ $hint }`: { $error }

# L'avviso di un percorso su cui si fa clic in un pannello la cui shell è su
# un'altra macchina, come via ssh, col percorso e il nome della macchina.
path-elsewhere = `{ $path }` è su { $host }, non su questo Mac. La riga di un file si apre lì in un editor che lo raggiunge via ssh, come VS Code, quando `[links] editor` lo nomina

# Gli avvisi di Visualizzazione rapida: di un percorso in un pannello la cui
# shell è su un'altra macchina, e, da tastiera, di niente sotto il puntatore.
quick-look-elsewhere = `{ $path }` è su { $host }, non su questo Mac: Visualizzazione rapida mostra solo i file di questo Mac
quick-look-nothing = Nessun link o percorso sotto il puntatore. Puntane uno, poi usa la scorciatoia di Visualizzazione rapida
