// Display metadata only. Never change sound bytes or their order.
constexpr uint64_t kOffset = 14695981039346656037ULL;
static uint64_t fingerprint(const Patch& patch, uint64_t hash) {
    for (auto v : patch) hash = (hash ^ v) * 1099511628211ULL;
    return hash;
}
#include "factory_names.h"

static std::string clean_title(std::string s, size_t limit = 22) {
    if (s.compare(0, 3, "\xef\xbb\xbf") == 0) s.erase(0, 3);
    for (char& c : s) if ((unsigned char)c < 32 || c == 127) c = ' ';
    s.erase(0, s.find_first_not_of(' '));
    size_t count = 0;
    for (size_t i = 0; i < s.size(); ++i)
        if ((s[i] & 0xc0) != 0x80 && ++count > limit) { s.resize(i); break; }
    s.erase(s.find_last_not_of(' ') + 1);
    return s;
}

static std::string describe(const Patch& x) {
    if (auto title = factory_title(x)) return title;
    static const char* a[] = {"Pulse","Saw","Tri","Sine"};
    static const char* b[] = {"Pulse","Saw","Tri","Noise"};
    std::string w1 = a[x[50]&3], w2 = b[x[51]&3];
    std::string wave = x[2]<35 ? w1 : x[2]>92 ? w2 : w1==w2 ? "Twin "+w1 : w1+"/"+w2;
    std::string mode = x[52]&2 ? "Ring " : x[52]&1 ? "Sync " : x[52]&16 ? "Drive " :
        x[7]>14 ? "FM " : x[60]==1 ? "Unison " : x[16]>8 ? "Glide " :
        x[58]==0 ? "Mono " : x[58]==1 ? "Legato " : x[58]==2 ? "Poly " : "";
    std::string shape = x[12]>57 ? " Swell" : x[12]>19 && x[15]>32 ? " Pad" :
        x[14]<32 && x[13]<65 ? " Pluck" : x[14]<25 ? " Fade" : x[15]>74 ? " Long" :
        x[15]<15 ? " Short" : x[12]>10 ? " Soft" : " Fast";
    std::string tone = x[53]==2 ? "HP " : x[53]==3 ? "BP " : x[53]>=4 ? "Notch " :
        x[4]>60 ? "Res " : x[3]<35 ? "Dark " : x[3]>90 ? "Open " : "";
    for (const auto& title : {mode+tone+wave+shape, mode+wave+shape, wave+shape})
        if (title.size()<=22) return title;
    return wave;
}
