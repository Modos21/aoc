#include "../include/aoc.hpp"

#include <fstream>
#include <sstream>

using namespace aoc;

std::string aoc::read_file(const std::string& path) {
    const std::ifstream file(path);

    if (!file) {
        throw std::runtime_error("Cannot open file: " + path);
    }

    std::ostringstream ss;
    ss << file.rdbuf();
    return ss.str();
}
