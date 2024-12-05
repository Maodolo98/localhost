# Étape 1 : Construire le projet
FROM rust:latest AS builder

# Définir le répertoire de travail
WORKDIR /usr/src/app

# Copier les fichiers du projet
COPY . .

# Compiler le serveur en mode release
RUN cargo build --release

# Étape 2 : Créer une image légère pour exécuter l'application
FROM debian:buster-slim

# Installer les dépendances minimales requises
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

# Définir le répertoire de travail
WORKDIR /usr/src/app

# Copier le binaire compilé depuis l'étape précédente
COPY --from=builder /usr/src/app/target/release/<nom-de-votre-binaire> /usr/local/bin/server

# Exposer le port utilisé par le serveur
EXPOSE 8080

# Commande pour lancer le serveur
CMD ["server", "--config", "/usr/src/app/config.json"]
