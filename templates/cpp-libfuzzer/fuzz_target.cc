#include <cstddef>
#include <cstdint>

extern "C" int LLVMFuzzerTestOneInput(const std::uint8_t* data, std::size_t size) {
    constexpr std::size_t kMaxInputBytes = 2 * 1024 * 1024;
    if (size > kMaxInputBytes) {
        return 0;
    }

    // Call the upstream parser or verifier here. Do not use network or secrets.
    (void)data;
    return 0;
}
