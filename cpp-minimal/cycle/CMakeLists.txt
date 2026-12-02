# 強い参照の循環の確認用。同じ .slint を別のターゲットに渡すので、生成先のディレクトリを分ける(subdirectory)
add_executable(cycle_demo cycle_demo.cpp)
target_link_libraries(cycle_demo PRIVATE Slint::Slint)
slint_target_sources(cycle_demo ${CMAKE_CURRENT_SOURCE_DIR}/../ui/main.slint)
