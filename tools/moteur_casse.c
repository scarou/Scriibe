/* Moteur factice pour les essais de la mise à jour (tools/moteurs_ci.sh, variable SCRIIBE_MOTEUR_CASSE du dépôt d'essai) :
   `--help` cite toutes les options obligatoires (le contrôle de la CI et celui de la mise à jour passent), mais le programme
   s'arrête tout de suite quand on le lance comme serveur : l'essai de démarrage doit le refuser. */
#include <stdio.h>
#include <string.h>

int main(int argc, char **argv) {
    for (int i = 1; i < argc; i++) {
        if (strcmp(argv[i], "--help") == 0 || strcmp(argv[i], "-h") == 0) {
            printf("whisper-server (moteur factice d'essai, volontairement cassé)\nOptions : %s\n", OPTIONS);
            return 0;
        }
    }
    fputs("moteur volontairement cassé (essai)\n", stderr);
    return 1;
}
