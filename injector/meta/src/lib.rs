// Le magic : séquence d'octets unique qu'on cherche dans le fichier
// pour localiser le meta-header. Valeur arbitraire mais distincte.
pub const MAGIC: u64 = 0xDEADBEEFCAFEBABEu64;

// La struct qui décrit où sont les deux ELF dans le fichier final.
// repr(C, packed) = disposition mémoire exacte, sans padding ajouté
// par le compilateur. Indispensable pour que les octets écrits par
// le binder correspondent exactement à ce que lit le stub.
#[repr(C, packed)]
pub struct MetaHeader {
    pub magic:    u64,  // toujours MAGIC, sert à localiser la struct
    pub offset_a: u64,  // à quel octet dans le fichier commence elf_a
    pub size_a:   u64,  // combien d'octets fait elf_a
    pub offset_b: u64,  // à quel octet dans le fichier commence elf_b
    pub size_b:   u64,  // combien d'octets fait elf_b
}

// Utilitaire : arrondit n au multiple de 8 supérieur.
// Sert à aligner les sections dans le fichier de sortie.
pub fn align8(n: usize) -> usize {
    (n + 7) & !7
}