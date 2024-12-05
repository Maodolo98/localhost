#!/bin/bash

# Nom de l'image et du conteneur
IMAGE_NAME="rust_server_image"
CONTAINER_NAME="rust_server_localhost"

# Étape 1 : Construire l'image Docker
echo "Construction de l'image Docker..."
docker build -t $IMAGE_NAME .

# Vérifier si un conteneur portant le même nom existe
if [ "$(docker ps -aq -f name=$CONTAINER_NAME)" ]; then
  echo "Arrêt et suppression de l'ancien conteneur..."
  docker stop $CONTAINER_NAME
  docker rm $CONTAINER_NAME
fi

# Étape 2 : Démarrer le conteneur Docker
echo "Démarrage du conteneur Docker..."
docker run -d \
  --name $CONTAINER_NAME \
  -p 8080:8080 \
  -v $(pwd)/config.json:/usr/src/app/config.json \
  -v $(pwd)/templates:/usr/src/app/templates \
  -v $(pwd)/errors:/usr/src/app/errors \
  $IMAGE_NAME

# Afficher les logs du conteneur
echo "Logs du serveur (appuyez sur Ctrl+C pour quitter) :"
docker logs -f $CONTAINER_NAME
