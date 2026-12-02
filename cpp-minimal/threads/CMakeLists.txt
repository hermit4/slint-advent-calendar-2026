# スレッドの確認用(A06 から引き継ぎ)。同じ ui/main.slint を、ファイルとして渡す
add_executable(thread_demo thread_demo.cpp)
target_link_libraries(thread_demo PRIVATE Slint::Slint)
slint_target_sources(thread_demo ${CMAKE_CURRENT_SOURCE_DIR}/../ui/main.slint)
