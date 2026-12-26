#pragma once

#include <iostream>
#include <optional>
#include <string>

namespace aoc {
    enum class Part {
        ONE,
        TWO
    };

    template <typename T>
    concept Solution = requires(const std::string& s, const typename T::ParsedInput& input) {
        typename T::ParsedInput;
        typename T::ResultType;

        { T::parse(s) } -> std::same_as<typename T::ParsedInput>;

        { T::part_one(input) } -> std::same_as<std::optional<typename T::ResultType>>;

        { T::part_two(input) } -> std::same_as<std::optional<typename T::ResultType>>;
    };

    template <Solution Day>
    void run(const Part part, const std::string& input) {
        auto parsed = Day::parse(input);

        switch (part) {
            case Part::ONE: {
                if (const auto res = Day::part_one(parsed); res.has_value()) {
                    std::cout << "Part 1: " << res.value() << "\n";
                } else {
                    std::cout << "Part 1 not yet implemented\n";
                }
                break;
            }
            case Part::TWO: {
                if (const auto res = Day::part_two(parsed); res.has_value()) {
                    std::cout << "Part 2: " << res.value() << "\n";
                } else {
                    std::cout << "Part 2 not yet implemented\n";
                }
                break;
            }
        }
    }

    std::string read_file(const std::string &path);
};
