#include <stdio.h>
#include <string.h>

int main(int argc, char *argv[])
{
    const char *w_exec = NULL;
    const char *p_exec = NULL;
    const char *l_exec = NULL;

    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "-w") == 0) {
            if (i + 1 >= argc) {
                fprintf(stderr, "Erreur: -w doit être suivi du nom de l'exécutable\n");
                return 1;
            }
            w_exec = argv[++i];
        } else if (strcmp(argv[i], "-p") == 0) {
            if (i + 1 >= argc) {
                fprintf(stderr, "Erreur: -p doit être suivi du nom de l'exécutable\n");
                return 1;
            }
            p_exec = argv[++i];
        } else if (strcmp(argv[i], "-l") == 0) {
            if (i + 1 >= argc) {
                fprintf(stderr, "Erreur: -l doit être suivi du nom de l'exécutable\n");
                return 1;
            }
            l_exec = argv[++i];
        } else {
            fprintf(stderr, "Option inconnue: %s\n", argv[i]);
            return 1;
        }
    }

    if (l_exec != NULL) {
        if (w_exec != NULL || p_exec != NULL) {
            fprintf(stderr, "Erreur: -l ne se combine pas avec -w/-p\n");
            return 1;
        }
        printf("Exécutable (-l) : %s\n", l_exec);
        return 0;
    }

    if (w_exec == NULL && p_exec == NULL) {
        fprintf(stderr, "Erreur: fournissez -l <exe> ou le duo -w <exe> et -p <exe>\n");
        return 1;
    }

    if (w_exec == NULL || p_exec == NULL) {
        fprintf(stderr, "Erreur: -w et -p doivent être fournis ensemble\n");
        return 1;
    }

    printf("Exécutable (-w) : %s\n", w_exec);
    printf("Exécutable (-p) : %s\n", p_exec);
    return 0;
}
