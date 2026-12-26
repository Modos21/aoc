cmake_minimum_required(VERSION 4.2)
project(aoc)

set(CMAKE_CXX_STANDARD 23)

if (MSVC)
    # warning level 4
    add_compile_options(/W4)
else()
    # additional warnings
    add_compile_options(-Wall -Wextra -Wpedantic -I include)
endif()



add_executable(aoc src/main.cpp ../framework/src/aoc.cpp)
