#first
***************************************************
Objectif : Créer un serveur HTTP en Rust avec gestion d'événements via epoll
Structure du projet :
Le projet est structuré en plusieurs modules :
server : Contient la logique principale pour démarrer et exécuter le serveur.
controller : Implémente la gestion des événements avec epoll.
request : Gère l'analyse et le traitement des requêtes HTTP.
response : Construit et envoie les réponses HTTP.
Étapes réalisées
1. Initialisation du serveur
Création d'un TcpListener pour écouter les connexions entrantes sur l'adresse 127.0.0.1:8080.
Configuration du TcpListener pour être non-bloquant afin de fonctionner avec epoll.
2. Gestion des événements avec epoll
Utilisation de la bibliothèque libc pour interagir avec les appels système Linux :
epoll_create1 : Crée une instance epoll.
epoll_ctl : Ajoute ou supprime des descripteurs de fichiers dans la liste des événements surveillés.
epoll_wait : Attend les événements déclenchés.
Implémentation d'une classe EpollController pour abstraire ces interactions :
add_fd : Ajoute un descripteur de fichier (fd) à epoll avec les événements à surveiller (par exemple, lecture ou écriture).
wait : Attend et renvoie les événements déclenchés.
handle_new_connection : Gère l'ajout de nouvelles connexions entrantes.
handle_client_data : Traite les données des clients connectés.
3. Analyse des requêtes HTTP
Utilisation du module request pour analyser les requêtes entrantes (extraction du chemin, des en-têtes, etc.).
Exemple de gestion : récupération de la requête et extraction du chemin demandé.
4. Envoi des réponses
Utilisation du module response pour construire des réponses HTTP.
Exemple de réponse :
Code 200 (OK).
Contenu de type text/plain avec un message simple.
5. Gestion des connexions
Conservation des connexions ouvertes dans une HashMap associant des descripteurs de fichiers (RawFd) à des TcpStream.
Suppression des connexions fermées ou inactives.
Fonctionnalités techniques clés
Mode non-bloquant : Permet au serveur de gérer plusieurs connexions sans attendre une réponse ou un événement.
epoll : Utilisé pour surveiller efficacement les événements sur plusieurs descripteurs de fichiers.
Modularité : La séparation en modules (request, response, etc.) rend le code plus lisible et maintenable.
Prochaine étape possible
Améliorer les fonctionnalités HTTP :
Gérer les méthodes HTTP (GET, POST, etc.).
Supporter différents types de contenu (HTML, JSON, etc.).
Servir des fichiers statiques :
Ajouter une fonction pour lire et renvoyer des fichiers depuis un répertoire (par exemple, index.html).
Gestion des erreurs :
Implémenter des réponses pour les erreurs (404 Not Found, 500 Internal Server Error, etc.).
Support HTTPS :
Ajouter le chiffrement avec TLS (via une bibliothèque comme rustls).
Tests et optimisation :
Écrire des tests pour chaque module.
Optimiser les performances pour les connexions multiples.
**********************************************************************************