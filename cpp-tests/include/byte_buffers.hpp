// Byte buffer cases shared by the exceptions-style and expected-style tests. Include it after the
// generated bindings, which declare RustBuffer and RustStream.
#pragma once

#include <cstdint>
#include <string>
#include <vector>

// Payloads that must cross the boundary unchanged.
inline std::vector<std::vector<uint8_t>> byte_payloads() {
    std::vector<uint8_t> all(256);
    for (size_t i = 0; i < all.size(); i++) {
        all[i] = static_cast<uint8_t>(i);
    }

    // A 1080p RGBA frame. 251 is prime, so a shifted or repeated block never matches.
    std::vector<uint8_t> frame(1920 * 1080 * 4);
    for (size_t i = 0; i < frame.size(); i++) {
        frame[i] = static_cast<uint8_t>(i % 251);
    }

    return {{}, {0}, {1, 0, 2, 0}, {0xc3, 0xa9, 0xff, 0x80}, all, frame};
}

// Serialized buffers no Rust call produces, by test name.
inline std::vector<uint8_t> malformed_bytes(const std::string &name) {
    if (name == "negative-bytes") {
        return {0xff, 0xff, 0xff, 0xff, 1, 2, 3};
    }
    if (name == "truncated-bytes") {
        return {0, 0, 0, 4, 1, 2, 3};
    }
    if (name == "truncated-length") {
        return {0, 0};
    }
    return {};
}

template <typename Converter>
std::vector<uint8_t> read_bytes(std::vector<uint8_t> &raw) {
    RustBuffer buf{};
    buf.capacity = raw.size();
    buf.len = raw.size();
    buf.data = raw.data();
    uniffi::RustStream stream(&buf);
    return Converter::read(stream);
}
