// FNV-1a fingerprints of decoded singles. Titles from Nord Lead 2 manual p. 101.
static const char* factory_title(const Patch& p) {
    switch (fingerprint(p, kOffset)) {
    case 0x3c804acf9d7be894ULL: return "Sawbrass";
    case 0xfcca593455d70c0cULL: return "Velocity strings";
    case 0x4db1e3412962d199ULL: return "Resonance pad";
    case 0x46a59fd240620dd0ULL: return "Hard string pad";
    case 0xecfbad8738ceb7ddULL: return "Resonance fade pad";
    case 0xe20c73b52e2ec98fULL: return "Portamento quints";
    case 0xab05a3adfb5675c2ULL: return "A fifth pad";
    case 0x4a60a711b017b951ULL: return "Pulse pad with FM";
    case 0xcc595a800fce3713ULL: return "Weather bass";
    case 0xea2b5a1822c62191ULL: return "Lead saw solo";
    case 0x848e67b0481b167eULL: return "Soft saw lead";
    case 0x97f892743dcaba73ULL: return "Zyntar";
    case 0xf91d0bef008f0915ULL: return "Arpeggiator down";
    case 0x6e7cfa3c88a5eaffULL: return "FM Metallic";
    case 0x4cbcaf15deae86dcULL: return "Attack bass";
    case 0x73df4e68437070c2ULL: return "Saw mono";
    case 0x72e37e0927c36123ULL: return "Osc 2 modulation";
    case 0x9b57c4c20004788bULL: return "Guitar 1";
    case 0x85f462a1c9a85926ULL: return "Violin";
    case 0xed5a9d7ff37b5babULL: return "Source bass";
    case 0x986b569514ebc453ULL: return "Perc Lead";
    case 0x4bdbd50485fda87fULL: return "FM Clavinet";
    case 0xd2f2d78bfe2b5e3fULL: return "Soft strings";
    case 0x29c3de87f65f8171ULL: return "S/H techno";
    case 0x411fff1c45dc8cadULL: return "Resonance sweep";
    case 0x87f27813a9b14a91ULL: return "Phaser";
    case 0xa4442b3d4231638aULL: return "Brite pad";
    case 0x02ce3a95c6e0e25bULL: return "Analog grand";
    case 0x53dc4743297d5969ULL: return "Electric piano 1";
    case 0xea1de93b948e9839ULL: return "Random Arpeggio";
    case 0x671a28ad76c034e4ULL: return "Clarinet";
    case 0xb6671a33dfe5aabfULL: return "Didjeridu";
    case 0xb5d8fa747e88e6feULL: return "Sax";
    case 0x443bb921ae7eee97ULL: return "String pad";
    case 0xe8418c9cb4195bb7ULL: return "Solo pulse";
    case 0x266a85b62f2981fbULL: return "Space pad";
    case 0xfcd1cac469b172a2ULL: return "Sample/hold";
    case 0xd66c015c7c92d212ULL: return "Saw legato solo";
    case 0xfb1c0185267dd80aULL: return "Echo sound";
    case 0xcd891a4529b20fd9ULL: return "Pulse solo";
    default: return nullptr;
    }
}
static const char* bank_title(uint64_t hash) {
    switch (hash) {
    case 0x6d584bb66fcceb6dULL: return "NL2 Factory";
    case 0x6da0db7a5a4dfaccULL: return "Card 1 B1";
    case 0xc715c184f9973452ULL: return "Card 1 B2";
    case 0xdbbcbb765620fab1ULL: return "Card 1 B3";
    case 0xbda99e3ba6d204d3ULL: return "Card 2 B1";
    case 0xa9b69b580451604cULL: return "Card 2 B2";
    case 0xf79a2cdf11175698ULL: return "Card 2 B3";
    case 0x19bbfc720bb40d0fULL: return "Card 3 B1";
    case 0x1f0b216f7c917029ULL: return "Card 3 B2";
    case 0xca1f3d7ccdc40f27ULL: return "Card 3 B3";
    case 0x72c113b219b70eb1ULL: return "Card 4 B1";
    case 0x7306f694251ada1eULL: return "Card 4 B2";
    case 0xdd1efbc015774b61ULL: return "Card 4 B3";
    default: return nullptr;
    }
}
