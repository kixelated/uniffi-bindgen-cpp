{{ type_name }} {{ ffi_converter_name }}::lift(RustBuffer buf) {
    auto stream = RustStream(&buf);
    auto ret = read(stream);

    rustbuffer_free(buf);

    return ret;
}

RustBuffer {{ ffi_converter_name }}::lower(const {{ type_name }} &val) {
    auto buf = rustbuffer_alloc(allocation_size(val));
    auto stream = RustStream(&buf);

    write(stream, val);

    return buf;
}

{{ type_name }} {{ ffi_converter_name }}::read(RustStream &stream) {
    int32_t count = 0;
    stream >> count;
    if (!stream) {
        {% call macros::fail("Byte buffer has a truncated length") %}
    }
    if (count < 0) {
        {% call macros::fail("Byte buffer has a negative length") %}
    }

    {{ type_name }} ret;
    ret.resize(static_cast<size_t>(count));
    stream.read(reinterpret_cast<char *>(ret.data()), count);
    if (stream.gcount() != count) {
        {% call macros::fail("Byte buffer is shorter than its length") %}
    }

    return ret;
}

void {{ ffi_converter_name }}::write(RustStream &stream, const {{ type_name }} &val) {
    // allocation_size refused anything longer than int32_t holds.
    stream << static_cast<int32_t>(val.size());
    stream.write(reinterpret_cast<const char *>(val.data()), static_cast<std::streamsize>(val.size()));
}

uint64_t {{ ffi_converter_name }}::allocation_size(const {{ type_name }} &val) {
    // Every lower sizes its value before allocating or writing it, so refusing here leaks nothing
    // when the refusal throws.
    if (val.size() > static_cast<size_t>(INT32_MAX)) {
        {% call macros::fail("Byte buffer is longer than INT32_MAX") %}
    }
    return static_cast<uint64_t>(sizeof(int32_t) + val.size());
}
