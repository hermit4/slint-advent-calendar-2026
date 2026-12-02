# 記事用の短い例(7 章)。同じ .slint を別のターゲットに渡すので、生成先のディレクトリを分ける
add_executable(worker_example worker_example.cpp)
target_link_libraries(worker_example PRIVATE Slint::Slint)
slint_target_sources(worker_example ${CMAKE_CURRENT_SOURCE_DIR}/../ui/main.slint)
