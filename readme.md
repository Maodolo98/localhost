# LOCALHOST

## Description

Ce projet est un serveur HTTP écrit en Rust, conçu pour servir des pages web statiques et gérer des requêtes HTTP conformément au protocole **HTTP/1.1**. L'objectif est de construire un serveur performant, robuste et compatible avec les navigateurs modernes, en suivant les spécifications suivantes :

- Compatibilité avec HTTP/1.1.
- Gestion des méthodes **GET**, **POST**, et **DELETE**.
- Prise en charge des téléchargements et des uploads de fichiers.
- Gestion des cookies et des sessions.
- Implémentation d'un système de gestion des erreurs.
- Compatible avec **CGI** pour exécuter des scripts dynamiques.
- Haute disponibilité et performance, résistant aux stress tests (disponibilité ≥ 99,5%).

Ce serveur est conçu sans utiliser de bibliothèques tierces comme **Tokio** ou **Nix**, afin de mettre en œuvre une gestion fine des opérations d'I/O non bloquantes et bas niveau à l'aide de **epoll**.

---

## Fonctionnalités

### Serveur HTTP
- Supporte les méthodes **GET**, **POST**, et **DELETE**.
- Gestion des requêtes avec des en-têtes et des corps.
- Réponses structurées selon le protocole HTTP/1.1.
- Gestion des cookies et sessions.

### Gestion des Erreurs
- Pages d'erreur personnalisées pour les codes :
  - **400** : Requête invalide.
  - **403** : Accès interdit.
  - **404** : Ressource non trouvée.
  - **405** : Méthode non autorisée.
  - **413** : Corps de requête trop volumineux.
  - **500** : Erreur interne du serveur.

### Support CGI
- Exécution de scripts dynamiques en fonction des extensions (par exemple : `.php`, `.py`).
- Gestion de l'environnement avec `PATH_INFO`.
- Support de la communication via le protocole CGI.

### Gestion de Configuration
- Lecture d'un fichier de configuration permettant :
  - Définir des hôtes et des ports multiples.
  - Configurer des routes avec des fichiers racine, redirections, méthodes autorisées, etc.
  - Spécifier des fichiers par défaut pour les répertoires.
  - Configurer les limites de taille des requêtes (uploads).

### Robustesse et Performance
- Utilisation de **epoll** pour des opérations I/O non bloquantes.
- Résistance aux stress tests avec **siege**.
- Garantie de haute disponibilité (≥ 99,5%).

---

## Installation

### Prérequis
- **Rust** (version stable ou nightly).
- **Cargo** pour gérer les dépendances et la compilation.
- Outils de stress test comme **siege** (optionnel).

### Étapes d'installation
1. Clonez ce dépôt :
   ```bash
   git clone https://learn.zone01dakar.sn/git/sedia/localhost.git
   cd localhost
   cargo run ```



## 🏆 Auteurs

[malcoulibaly](https://learn.zone01dakar.sn/git/malcoulibaly)

[sedia](https://learn.zone01dakar.sn/git/sedia)

[maolo](https://learn.zone01dakar.sn/git/maolo)