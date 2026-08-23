cmake_minimum_required(VERSION 3.22.1)
project(example_assetsapi LANGUAGES C CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

include(FetchContent)

FetchContent_Declare(
    fmt
    GIT_REPOSITORY https://github.com/fmtlib/fmt.git
    GIT_TAG 10.2.1
)
FetchContent_MakeAvailable(fmt)

FetchContent_Declare(
    preloader_android
    GIT_REPOSITORY https://github.com/LiteLDev/preloader-android.git
    GIT_TAG 0.1.20
)

FetchContent_GetProperties(preloader_android)
if(NOT preloader_android_POPULATED)
    FetchContent_Populate(preloader_android)

    file(READ "${preloader_android_SOURCE_DIR}/src/pl/Logger.h" LOGGER_CONTENT)
    string(REPLACE "#include <format>"         "#include <fmt/format.h>"      LOGGER_CONTENT "${LOGGER_CONTENT}")
    string(REPLACE "std::vformat"              "fmt::vformat"                  LOGGER_CONTENT "${LOGGER_CONTENT}")
    string(REPLACE "std::make_format_args"     "fmt::make_format_args"         LOGGER_CONTENT "${LOGGER_CONTENT}")
    file(WRITE "${preloader_android_SOURCE_DIR}/src/pl/Logger.h" "${LOGGER_CONTENT}")

    add_subdirectory(${preloader_android_SOURCE_DIR} ${preloader_android_BINARY_DIR})
endif()

target_link_libraries(preloader PUBLIC fmt::fmt)

include_directories(
    ${CMAKE_SOURCE_DIR}/src
)

file(GLOB_RECURSE GAME_SOURCES
    "${CMAKE_SOURCE_DIR}/src/*.cpp"
    "${CMAKE_SOURCE_DIR}/src/*.c"
)

set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} -O2 -fvisibility=hidden -ffunction-sections -fdata-sections -fdeclspec -fexceptions -w")
set(CMAKE_C_FLAGS   "${CMAKE_C_FLAGS}   -O2 -fvisibility=hidden -ffunction-sections -fdata-sections -fdeclspec -w")
set(CMAKE_SHARED_LINKER_FLAGS "${CMAKE_SHARED_LINKER_FLAGS} -Wl,--gc-sections,--strip-all -s")

add_library(example_assetsapi SHARED ${GAME_SOURCES})
target_include_directories(example_assetsapi PRIVATE
    ${CMAKE_SOURCE_DIR}/src
)

find_library(android-lib android)
find_library(log-lib log)

if(CMAKE_ANDROID_ARCH_ABI STREQUAL "arm64-v8a")
    set(RCINTERNAL "${CMAKE_CURRENT_SOURCE_DIR}/dist/libAssetsAPI.so")
else()
    message(FATAL_ERROR "Unsupported ABI: ${CMAKE_ANDROID_ARCH_ABI}")
endif()

target_link_libraries(example_assetsapi
    preloader
    ${RCINTERNAL}
    ${log-lib}
    ${android-lib}
    dl
)
