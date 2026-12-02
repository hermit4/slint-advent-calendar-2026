// C++ でのスレッドの確認。10ms の slint::Timer の実際の間隔の最大値を、ウォームアップ 1 秒の後の 2 秒間で測る。
// 使い方: thread_demo <idle|ui-block|worker|worker-blocking|ui-deadlock>
#include "main.h"

#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <thread>

using namespace std::chrono_literals;
using Clock = std::chrono::steady_clock;

int main(int argc, char **argv)
{
    std::string mode = argc > 1 ? argv[1] : "idle";
    auto ui = AppWindow::create();
    slint::ComponentWeakHandle<AppWindow> weak(ui);
    ui->show();

    slint::Timer warm, probe, trigger, stop;
    Clock::time_point last;
    double max_ms = 0;
    int n = 0;
    std::atomic<int> blocking_result { -1 }; // ワーカーが書き、UI スレッドが最後に読む

    warm.start(slint::TimerMode::SingleShot, 1s, [&] {
        last = Clock::now();
        probe.start(slint::TimerMode::Repeated, 10ms, [&] {
            auto now = Clock::now();
            max_ms = std::max(max_ms, std::chrono::duration<double, std::milli>(now - last).count());
            last = now;
            ++n;
        });
        stop.start(slint::TimerMode::SingleShot, 2s, [&] {
            std::printf("cpp mode=%s gap_max_ms=%.1f gap_n=%d", mode.c_str(), max_ms, n);
            if (mode == "worker-blocking")
                std::printf(" blocking_invoke の戻り値(counter)=%d", blocking_result.load());
            std::printf("\n");
            slint::quit_event_loop();
        });
        trigger.start(slint::TimerMode::SingleShot, 300ms, [&] {
            if (mode == "ui-block") {
                std::this_thread::sleep_for(1s); // UI スレッドで直接ブロック
            } else if (mode == "worker") {
                std::thread([weak] {
                    std::this_thread::sleep_for(1s);
                    slint::invoke_from_event_loop([weak] {
                        if (auto h = weak.lock()) (*h)->global<Status>().set_message("完了");
                    });
                }).detach();
            } else if (mode == "worker-blocking") {
                // ワーカーから、UI の値を読む(完了まで待つ。sleep などの負荷はなく、軽い呼び出し)
                std::thread([weak, &blocking_result] {
                    int v = slint::blocking_invoke_from_event_loop([weak] {
                        auto h = weak.lock();
                        return (*h)->get_counter();
                    });
                    blocking_result = v;
                }).detach();
            } else if (mode == "ui-deadlock") {
                // 見張り: 2 秒たっても戻らなければ、デッドロックとして報告して終了する
                std::thread([&] {
                    std::this_thread::sleep_for(1500ms);
                    std::printf("cpp mode=ui-deadlock UI スレッドから blocking_invoke_from_event_loop を呼ぶと、1.5 秒たっても戻らなかった(デッドロック)\n");
                    std::fflush(stdout);
                    std::_Exit(0);
                }).detach();
                slint::blocking_invoke_from_event_loop([] { return 1; });
                std::printf("cpp mode=ui-deadlock 戻ってきた(想定外)\n");
            }
        });
    });
    slint::run_event_loop();
    return 0;
}
