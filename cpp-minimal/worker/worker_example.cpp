// 記事用の短い例: ワーカースレッドから UI を更新し、UI の値を読む。
#include "main.h"

#include <cstdio>
#include <thread>

// 例 1: invoke_from_event_loop で UI スレッドに依頼し、その中で lock() して、プロパティを更新する
void update_from_worker(slint::ComponentWeakHandle<AppWindow> weak)
{
    slint::invoke_from_event_loop([weak] {
        if (auto handle = weak.lock()) { // UI スレッドの中で、強い参照を取る
            (*handle)->set_counter(100);
        }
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
    slint::ComponentWeakHandle<AppWindow> weak(ui);
    ui->show();

    int read_back = -1;
    std::thread worker([weak, &read_back] {
        update_from_worker(weak); // 先に依頼したものが先に実行される
        read_back = read_from_worker(weak);
        slint::invoke_from_event_loop([] { slint::quit_event_loop(); }); // 終了も UI スレッドに頼む
    });

    slint::run_event_loop();
    worker.join(); // イベントループの外で待つ(ワーカーは終了済み)
    std::printf("cpp worker_example ワーカーが読んだ値=%d(期待 100) UI の値=%d\n", read_back, ui->get_counter());
    return 0;
}
