# L'annuaire d'Epicube Craft (parties en ligne, invitations, relais, skins) : construit depuis les sources
# d'une version publiee. Le contexte ne garde que ce qu'il lui faut (voir construire-annuaire.sh) :
#
#   sh construire-annuaire.sh v0.20.0
FROM rust:1.98-bookworm AS construction
WORKDIR /src
COPY . .
# Seules l'annuaire et le pont (l'experience Roblox) entrent dans l'espace de travail : le jeu, ses fenetres
# et son son ne sont pas construits ici. Le pont est repris de cette etape par construire-annuaire.sh.
RUN sed -i 's/^members = .*/members = ["shared", "modkit", "annuaire", "pont"]/' Cargo.toml \
 && cargo build --release -p annuaire -p pont

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=construction /src/target/release/epicube-craft-annuaire /usr/local/bin/epicube-craft-annuaire
USER 10001:10001
ENV ANNUAIRE_ADRESSE=0.0.0.0:8790 ANNUAIRE_DONNEES=/donnees
EXPOSE 8790 25602
CMD ["/usr/local/bin/epicube-craft-annuaire"]
