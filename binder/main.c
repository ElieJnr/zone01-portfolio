#include <stdio.h>
#include <string.h>

static int dump_elf_hex(const char *path)
{
    FILE *f = fopen(path, "rb");
    if (!f)
    {
        perror(path);
        return 1;
    }

    unsigned char magic[4];
    if (fread(magic, 1, 4, f) != 4 || memcmp(magic, "\x7f"
                                                    "ELF",
                                             4) != 0)
    {
        fprintf(stderr, "%s n'est pas un fichier ELF valide\n", path);
        fclose(f);
        return 1;
    }

    if (fseek(f, 0, SEEK_SET) != 0)
    {
        perror("fseek");
        fclose(f);
        return 1;
    }

    unsigned char buf[16];
    size_t offset = 0, n;
    while ((n = fread(buf, 1, sizeof buf, f)) > 0)
    {
        printf("%08zx :", offset);
        for (size_t i = 0; i < n; ++i)
        {
            printf(" %02x", buf[i]);
        }
        putchar('\n');
        offset += n;
    }

    if (ferror(f))
    {
        perror("fread");
        fclose(f);
        return 1;
    }

    fclose(f);
    return 0;
}

int calc_offset_injection(const char *path)
{
    FILE *f = fopen(path, "rb");
    if (!f)
    {
        perror(path);
        return 1;
    }

    unsigned char magic[4];
    if (fread(magic, 1, sizeof magic, f) != sizeof magic)
    {
        fprintf(stderr, "Impossible de lire l'en-tête de %s\n", path);
        fclose(f);
        return 1;
    }

    if (memcmp(magic, "\x7f"
                      "ELF",
               sizeof magic) == 0)
    {
        printf("%s les 4 premiers octets sont: ", magic);
        printf("%s est un fichier ELF valide\n", path);
    }
    else
    {
        printf("%s n'est pas un fichier ELF valide (magic: %02x %02x %02x %02x)\n",
               path, magic[0], magic[1], magic[2], magic[3]);
        fclose(f);
        return 1;
    }

    fclose(f);
    return 0;
}

int main(int argc, char *argv[])
{
    const char *w_exec = NULL;
    const char *p_exec = NULL;
    const char *l_exec = NULL;

    for (int i = 1; i < argc; ++i)
    {
        if (strcmp(argv[i], "-w") == 0)
        {
            if (i + 1 >= argc)
            {
                fprintf(stderr, "Erreur: -w doit être suivi du nom de l'exécutable\n");
                return 1;
            }
            w_exec = argv[++i];
        }
        else if (strcmp(argv[i], "-p") == 0)
        {
            if (i + 1 >= argc)
            {
                fprintf(stderr, "Erreur: -p doit être suivi du nom de l'exécutable\n");
                return 1;
            }
            p_exec = argv[++i];
        }
        else if (strcmp(argv[i], "-l") == 0)
        {
            if (i + 1 >= argc)
            {
                fprintf(stderr, "Erreur: -l doit être suivi du nom de l'exécutable\n");
                return 1;
            }
            l_exec = argv[++i];
        }
        else
        {
            fprintf(stderr, "Option inconnue: %s\n", argv[i]);
            return 1;
        }
    }

    if (l_exec != NULL)
    {
        if (w_exec != NULL || p_exec != NULL)
        {
            fprintf(stderr, "Erreur: -l ne se combine pas avec -w/-p\n");
            return 1;
        }
        return dump_elf_hex(l_exec);
    }

    if (w_exec == NULL && p_exec == NULL)
    {
        fprintf(stderr, "Erreur: fournissez -l <exe> ou le duo -w <exe> et -p <exe>\n");
        return 1;
    }

    if (w_exec == NULL || p_exec == NULL)
    {
        fprintf(stderr, "Erreur: -w et -p doivent être fournis ensemble\n");
        return 1;
    }

    printf("Exécutable (-w) : %s\n", w_exec);
    printf("Exécutable (-p) : %s\n", p_exec);

    calc_offset_injection(w_exec);
    return 0;
}
