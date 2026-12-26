#include "../../framework/include/aoc.hpp"
#include <sstream>

struct Input {

};

class Day01 {
public:
    using ParsedInput = Input;
    using ResultType = int;

    static ParsedInput parse(const std::string &source) {
        std::istringstream ss(source);

        std::string line;
        while (std::getline(ss, line)) {
            std::cout << line << "\n";
        }

        return Input {};
    }

    static std::optional<ResultType> part_one(const ParsedInput &input) {
        return std::nullopt;
    }

    static std::optional<ResultType> part_two(const ParsedInput &input) {
        return std::nullopt;
    }
};

int main() {
    const std::string s = aoc::read_file("../../input/input.txt");

    aoc::run<Day01>(aoc::Part::ONE, s);
}
