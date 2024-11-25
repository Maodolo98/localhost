1. Crate server : Le cœur du serveur HTTP
.Créer un TcpListener pour écouter sur une adresse et un port spécifiques.
.Configurer le multiplexeur d'événements avec epoll.
.Ajouter le socket d'écoute (TcpListener) au epoll pour surveiller les nouvelles connexions.
.Lorsqu'une connexion est acceptée, ajouter le descripteur de fichier du .TcpStream au epoll pour surveiller les événements en lecture/écriture.
.Lire les données du client, traiter la requête et envoyer une réponse.

2. Crate request : Gestion des requêtes HTTP
Rôle : Ce crate gérera l'analyse des requêtes HTTP entrantes (GET, POST, DELETE).
Fichier principal : request/src/lib.rs
Tu y implémenteras des fonctions comme :
Lecture des requêtes HTTP.
Parsing des en-têtes et de la méthode.
Extraction du corps de la requête si nécessaire (par exemple, pour POST).
3. Crate response : Gestion des réponses HTTP
Rôle : Ce crate s'occupera de la création des réponses HTTP, y compris les codes de statut, les en-têtes et le corps de la réponse.
Fichier principal : response/src/lib.rs
Fonctions pour générer les différentes réponses HTTP en fonction de la requête (par exemple, renvoyer un fichier statique, générer une page d'erreur, ou exécuter un CGI).
4. Crate config : Gestion du fichier de configuration
Rôle : Ce crate lira et analysera le fichier de configuration du serveur (par exemple, les ports, les chemins, les règles de routage).
Fichier principal : config/src/lib.rs
Lecture et parsing du fichier .toml ou .json pour configurer le serveur.
Gestion des chemins, des fichiers d'erreur, et des limites de taille des fichiers uploadés.
5. Crate utils : Utilitaires généraux
Rôle : Ce crate contiendra des utilitaires généraux qui peuvent être partagés entre les autres modules, comme des fonctions de gestion de fichiers, des fonctions de logging, etc.
Fichier principal : utils/src/lib.rs
Utilitaires comme la gestion des fichiers statiques, les logs, etc.

*****************mise en œuvre de la logique de base du serveur. **************************

    
src/
├── main.rs                 # Point d'entrée principal
├── server/                 # Démarrage du serveur
│   └── lib.rs              # Module principal pour le serveur
├── request/                # Analyse des requêtes
│   └── lib.rs              # Module principal pour les requêtes
├── response/               # Création des réponses HTTP
│   └── lib.rs              # Module principal pour les réponses
└── controller/             # Gestion des événements avec epoll
    └── lib.rs              # Module principal pour epoll

*******************************************************************************************