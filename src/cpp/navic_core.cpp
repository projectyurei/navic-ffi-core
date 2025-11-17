#include "navic_core.h"

#include <cstdio>

extern "C" float process_data_preview(const std::uint8_t *data, std::size_t data_len) {
    const std::size_t preview_len = data_len < 8 ? data_len : 8;

    std::printf("[navic_core] received %zu bytes. preview:", data_len);
    for (std::size_t i = 0; i < preview_len; ++i) {
        std::printf(" %02X", static_cast<unsigned int>(data[i]));
    }
    std::printf("\n");

    return 0.75f;
}
