cmake_minimum_required(VERSION 3.21)
project(cpp_minimal LANGUAGES CXX)

# 導入済みの Slint(ビルド済みバイナリなど。CMAKE_PREFIX_PATH で指す)が 1.19.1 ちょうどであれば使い、
# 無ければ FetchContent で取得してビルドする(v1.19.1 に固定。テンプレートの release/1 は動く参照)
find_package(Slint 1.19.1 EXACT QUIET)
if (NOT Slint_FOUND)
  message(STATUS "Slint が見つからないため、FetchContent で v1.19.1 を取得してビルドします")
  include(FetchContent)
  FetchContent_Declare(
    Slint
    GIT_REPOSITORY https://github.com/slint-ui/slint.git
    GIT_TAG v1.19.1
    GIT_SHALLOW TRUE
    SOURCE_SUBDIR api/cpp
  )
  FetchContent_MakeAvailable(Slint)
endif()

add_executable(cpp_minimal src/main.cpp)
target_link_libraries(cpp_minimal PRIVATE Slint::Slint)
# プロジェクトファイル(slint-project.json)のあるディレクトリを渡す
slint_target_sources(cpp_minimal .)

# 以下は 6〜7 章の確認用(スレッドと参照の循環)。最小例だけなら不要
add_subdirectory(threads)
add_subdirectory(cycle)
add_subdirectory(worker)
