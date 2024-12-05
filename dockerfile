FROM rust:latest AS builder


WORKDIR /usr/src/app


COPY . .

# Construire le binaire en mode release
RUN cargo build --release

# Étape 2 : Création de l'image minimale pour l'exécution
FROM ubuntu:22.04


RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*


WORKDIR /usr/src/app


COPY --from=builder /usr/src/app/target/release/localhost /usr/local/bin/server

# Copier les dossiers nécessaires
COPY ./config.JSON ./config.JSON


EXPOSE 8080


CMD ["server", "--config", "/usr/src/app/config.JSON"]
