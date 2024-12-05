# Étape 1 : Construire l'application
FROM rust:1.73 as builder

WORKDIR /usr/src/app
COPY . .  

RUN cargo build --release

# Étape 2 : Image finale avec Rust et Cargo
FROM rust:1.73

WORKDIR /usr/src/app

# Copier tout le projet pour exécuter avec `cargo run`
COPY --from=builder /usr/src/app /usr/src/app

# Exposer le port utilisé par votre serveur
EXPOSE 8080

# Commande pour démarrer le serveur
CMD ["cargo", "run", "--release"]
