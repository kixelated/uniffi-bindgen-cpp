// Byte buffers under the exceptions style. c_api covers the rest of this fixture.
#include <capi.hpp>

#include <byte_buffers.hpp>

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <stdexcept>

// Unlike test_common.hpp's asserts, this survives a release build.
#define CHECK(expr)                                                              \
    do {                                                                         \
        if (!(expr)) {                                                           \
            std::fprintf(stderr, "%s:%d: CHECK failed: %s\n", __FILE__, __LINE__, #expr); \
            std::abort();                                                        \
        }                                                                        \
    } while (0)

using Converter = capi::uniffi::FfiConverterBytes;

template <typename F>
bool throws(F call) {
    try {
        call();
    } catch (const std::runtime_error &) {
        return true;
    }
    return false;
}

void round_trips() {
    for (const auto &payload : byte_payloads()) {
        CHECK(capi::capi_echo_bytes(payload) == payload);
    }
}

// The wire format is a big-endian int32_t length, then the bytes.
void wire_format() {
    auto buf = Converter::lower({0, 0xff, 7});
    auto raw = std::vector<uint8_t>(buf.data, buf.data + buf.len);
    // Rust allocates the buffer zeroed at its full length.
    CHECK((raw == std::vector<uint8_t>{0, 0, 0, 3, 0, 0xff, 7}));
    CHECK((Converter::lift(buf) == std::vector<uint8_t>{0, 0xff, 7}));

    // A read stops at its own length, leaving what follows.
    auto two = std::vector<uint8_t>{0, 0, 0, 1, 5, 0, 0, 0, 0};
    CHECK((read_bytes<Converter>(two) == std::vector<uint8_t>{5}));
}

void malformed() {
    for (auto name : {"negative-bytes", "truncated-bytes", "truncated-length"}) {
        auto raw = malformed_bytes(name);
        CHECK(!raw.empty());
        CHECK(throws([&] { read_bytes<Converter>(raw); }));
    }
}

int main(int argc, char **argv) {
    if (argc > 1 && std::strcmp(argv[1], "oversized") == 0) {
        auto payload = std::vector<uint8_t>(static_cast<size_t>(INT32_MAX) + 1);
        // Refused before Rust sees it, which would panic on the wrapped length instead.
        CHECK(throws([&] { Converter::allocation_size(payload); }));
        CHECK(throws([&] { capi::capi_echo_bytes(payload); }));
        return 0;
    }

    round_trips();
    wire_format();
    malformed();
    return 0;
}
