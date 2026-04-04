// bypass_lab_safe.c
// Version pédagogique et sûre : chiffre/déchiffre un fichier, ajoute 101MB de padding,
// effectue la boucle et la pause 101s, puis restaure le fichier.
// NE LANCE PAS le binaire déchiffré — à des fins d'analyse seulement.

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <time.h>
#include <windows.h>

#define PADDING_SIZE ((size_t)101 * 1024 * 1024) // 101 Mo
#define SLEEP_SECONDS 101
#define LOOP_COUNT 100001
#define XOR_KEY 0x5A

// Simple CRC32 (table generation)
static uint32_t crc_table[256];
void make_crc_table(void) {
    uint32_t c;
    for (uint32_t n = 0; n < 256; n++) {
        c = n;
        for (int k = 0; k < 8; k++) {
            if (c & 1) c = 0xEDB88320L ^ (c >> 1);
            else c = c >> 1;
        }
        crc_table[n] = c;
    }
}
uint32_t update_crc(uint32_t crc, const unsigned char *buf, size_t len) {
    uint32_t c = crc ^ 0xFFFFFFFF;
    for (size_t i = 0; i < len; i++) {
        c = crc_table[(c ^ buf[i]) & 0xFF] ^ (c >> 8);
    }
    return c ^ 0xFFFFFFFF;
}

// XOR encrypt/decrypt in-place
void xor_buf(unsigned char *buf, size_t len, unsigned char key) {
    for (size_t i = 0; i < len; i++) buf[i] ^= key;
}

int file_read_all(const char *path, unsigned char **out_buf, size_t *out_len) {
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    if (fseek(f, 0, SEEK_END) != 0) { fclose(f); return -1; }
    long size = ftell(f);
    if (size < 0) { fclose(f); return -1; }
    rewind(f);
    unsigned char *buf = (unsigned char*) malloc((size_t)size);
    if (!buf) { fclose(f); return -1; }
    if (fread(buf, 1, (size_t)size, f) != (size_t)size) { free(buf); fclose(f); return -1; }
    fclose(f);
    *out_buf = buf; *out_len = (size_t)size;
    return 0;
}

int file_write_all(const char *path, const unsigned char *buf, size_t len) {
    FILE *f = fopen(path, "wb");
    if (!f) return -1;
    size_t w = fwrite(buf, 1, len, f);
    fclose(f);
    return (w == len) ? 0 : -1;
}

int main(int argc, char **argv) {
    if (argc != 2) {
        printf("Usage: %s <target-file>\n", argv[0]);
        printf("Ex: %s C:\\Windows\\System32\\notepad.exe\n", argv[0]);
        return 1;
    }
    const char *target = argv[1];

    make_crc_table();

    printf("[*] Bypass_lab_safe - exécution pédagogique (NE PAS UPLOADER)\n");
    printf("[*] Fichier cible : %s\n", target);

    // 1) Lire le fichier cible
    unsigned char *buf = NULL;
    size_t buf_len = 0;
    if (file_read_all(target, &buf, &buf_len) != 0) {
        printf("[!] Impossible de lire le fichier cible.\n");
        return 1;
    }
    printf("[*] Taille originale : %zu bytes\n", buf_len);

    // 2) Calculer CRC32 avant (pour vérification externe)
    uint32_t crc_before = update_crc(0, buf, buf_len);
    printf("[*] CRC32 avant : 0x%08X\n", crc_before);

    // 3) Chiffrement (XOR) - en mémoire
    unsigned char *enc_buf = (unsigned char*) malloc(buf_len);
    if (!enc_buf) { free(buf); printf("[!] Mémoire insuffisante.\n"); return 1; }
    memcpy(enc_buf, buf, buf_len);
    xor_buf(enc_buf, buf_len, (unsigned char)XOR_KEY);

    // 4) Ecrire fichier chiffré
    char enc_name[MAX_PATH];
    snprintf(enc_name, sizeof(enc_name), "%s.enc", target);
    if (file_write_all(enc_name, enc_buf, buf_len) != 0) {
        printf("[!] Impossible d'écrire le fichier chiffré.\n");
        free(buf); free(enc_buf); return 1;
    }
    printf("[*] Fichier chiffré écrit : %s (taille %zu)\n", enc_name, buf_len);

    // 5) Ajouter 101MB de padding (append zeros)
    FILE *fe = fopen(enc_name, "ab");
    if (!fe) { printf("[!] Impossible d'ouvrir pour append.\n"); free(buf); free(enc_buf); return 1; }
    size_t to_write = PADDING_SIZE;
    const size_t chunk = 1024 * 1024; // écrire par chunks de 1MB pour la mémoire
    unsigned char *zero_chunk = (unsigned char*) calloc(1, chunk);
    if (!zero_chunk) { fclose(fe); free(buf); free(enc_buf); printf("[!] Mémoire insuf.\n"); return 1; }
    while (to_write > 0) {
        size_t w = (to_write > chunk) ? chunk : to_write;
        if (fwrite(zero_chunk, 1, w, fe) != w) { printf("[!] Erreur écriture padding.\n"); free(zero_chunk); fclose(fe); free(buf); free(enc_buf); return 1; }
        to_write -= w;
    }
    free(zero_chunk);
    fclose(fe);
    printf("[*] Padding de 101MB ajouté au fichier enc.\n");

    // 6) Boucle d'incrémentation jusqu'à 100001
    printf("[*] Boucle d'incrémentation jusqu'à %d...\n", LOOP_COUNT);
    volatile int counter = 0;
    while (counter < LOOP_COUNT) {
        counter++;
    }

    // 7) Pause 101s et vérification du temps
    printf("[*] Sleep %d secondes...\n", SLEEP_SECONDS);
    time_t tstart = time(NULL);
    Sleep(SLEEP_SECONDS * 1000);
    time_t tend = time(NULL);
    double delta = difftime(tend, tstart);
    printf("[*] Temps écoulé signalé : %.0f secondes\n", delta);
    if (delta < SLEEP_SECONDS) {
        printf("[!] Le délai requis n'a pas été atteint. Abandon.\n");
        free(buf);
        free(enc_buf);
        return 1;
    }

    // 8) Restaurer : lire le fichier enc, retirer padding et déchiffrer
    unsigned char *enc_full = NULL;
    size_t enc_full_len = 0;
    if (file_read_all(enc_name, &enc_full, &enc_full_len) != 0) {
        printf("[!] Impossible de relire le fichier chiffré.\n");
        free(buf); free(enc_buf); return 1;
    }
    printf("[*] Taille du fichier chiffré (avec padding) : %zu bytes\n", enc_full_len);

    // Enlever padding : on sait que original len = buf_len ; récupérons uniquement cette partie
    if (enc_full_len < buf_len) {
        printf("[!] Taille inattendue du fichier chiffré.\n");
        free(buf); free(enc_buf); free(enc_full); return 1;
    }
    unsigned char *enc_original_part = enc_full; // les premiers buf_len octets
    // déchiffrer cette portion
    xor_buf(enc_original_part, buf_len, (unsigned char)XOR_KEY);

    // écrire le fichier déchiffré
    char dec_name[MAX_PATH];
    snprintf(dec_name, sizeof(dec_name), "%s.dec", target);
    if (file_write_all(dec_name, enc_original_part, buf_len) != 0) {
        printf("[!] Impossible d'écrire le fichier déchiffré.\n");
        free(buf); free(enc_buf); free(enc_full); return 1;
    }
    printf("[*] Fichier déchiffré écrit : %s (taille %zu)\n", dec_name, buf_len);

    // 9) Calculer CRC après et afficher
    uint32_t crc_after = update_crc(0, enc_original_part, buf_len);
    printf("[*] CRC32 après restauration : 0x%08X\n", crc_after);
    if (crc_before == crc_after) {
        printf("[*] CRC avant == CRC après : le fichier a été correctement restauré.\n");
    } else {
        printf("[!] CRC différent : la restauration a échoué ou le fichier a été modifié.\n");
    }

    // nettoyage
    free(buf);
    free(enc_buf);
    free(enc_full);

    printf("[*] Fin.\n");
    return 0;
}
