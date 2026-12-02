// 記事用の短い例: ワーカースレッドから UI を更新し、UI の値を読む。
#include "main.h"

#include <cstdio>
#include <thread>

// 例 1: invoke_from_event_loop で UI スレッドに依頼し、その中で lock() して、プロパティを更新する。
//       更新のあとに終了を依頼するので、同じ関数の中に書く(別々に依頼した順序には頼らない)
void update_and_quit_from_worker(slint::ComponentWeakHandle<AppWindow> weak)
{
    slint::invoke_from_event_loop([weak] {
        if (auto handle = weak.lock()) { // UI スレッドの中で、強い参照を取る
            (*handle)->set_counter(100);
        }
        slint::quit_event_loop(); // ワーカーの仕事が終わったので、ここで初めてイベントループを終わらせる
    });
}

// 例 2: blocking_invoke_from_event_loop で、UI スレッドで実行した結果(UI の値)を受け取る
int read_from_worker(slint::ComponentWeakHandle<AppWindow> weak)
{
    return slint::blocking_invoke_from_event_loop([weak] {
        if (auto handle = weak.lock()) {
            return (*handle)->get_counter();
        }
        return -1; // コンポーネントが破棄済み
    });
}

int main()
{
    auto ui = AppWindow::create();
    ui->set_counter(7);
    slint::ComponentWeakHandle<AppWindow> weak(ui);
    ui->show();

    int read_back = -1;
    std::thread worker([weak, &read_back] {
        read_back = read_from_worker(weak);   // 更新の前に読むので、初期値の 7 が返る
        update_and_quit_from_worker(weak);
    });

    // ウィンドウを閉じても、quit_event_loop() が呼ばれるまでイベントループを終わらせない。
    // 既定の QuitOnLastWindowClosed だと、ワーカーが blocking_invoke_from_event_loop で待っている間に
    // ウィンドウが閉じられたとき、イベントループが終わって待ち続けるおそれがある
    slint::run_event_loop(slint::EventLoopMode::RunUntilQuit);
    worker.join(); // ワーカーは update_and_quit_from_worker() を呼んだあとで、すぐ終わる
    std::printf("cpp worker_example ワーカーが読んだ値=%d(期待 7) UI の値=%d(期待 100)\n", read_back, ui->get_counter());
    return 0;
}
