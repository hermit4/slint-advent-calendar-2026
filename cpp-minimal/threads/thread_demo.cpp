// C++ でのスレッドの確認。
// 使い方: thread_demo <モード>
//   idle / ui-block / worker / worker-blocking / ui-deadlock : 10ms の slint::Timer の実際の間隔の最大値を、ウォームアップ 1 秒の後の 2 秒間で測る
//   update-check      : ワーカーから invoke_from_event_loop + lock() で UI を更新し、UI スレッドで実行されたことと、更新後の値を確かめる
//   blocking-readback : ワーカーから blocking_invoke_from_event_loop で UI の値を読み、書き、読み戻す
//   join-safe         : ワーカーが終わってから、イベントループの外で join する(デッドロックしない構成)
//   close-early-default / close-early-rununtilquit : ワーカーが blocking_invoke_from_event_loop を呼ぶ前にウィンドウを閉じる(既定のモードと RunUntilQuit)
//   join-deadlock     : UI スレッドが join で待っている間に、ワーカーが blocking_invoke_from_event_loop を呼ぶ(デッドロックする構成)
#include "main.h"

#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <thread>

using namespace std::chrono_literals;
using Clock = std::chrono::steady_clock;

// 見張り: 指定の時間たっても終わらなければ、報告して終了する
static void watchdog(std::chrono::milliseconds limit, const char *message)
{
    std::thread([limit, message] {
        std::this_thread::sleep_for(limit);
        std::printf("%s\n", message);
        std::fflush(stdout);
        std::_Exit(0);
    }).detach();
}

int main(int argc, char **argv)
{
    std::string mode = argc > 1 ? argv[1] : "idle";
    const auto ui_thread = std::this_thread::get_id();
    auto ui = AppWindow::create();
    slint::ComponentWeakHandle<AppWindow> weak(ui);
    ui->show();

    slint::Timer warm, probe, trigger, stop;
    Clock::time_point last;
    double max_ms = 0;
    int n = 0;
    std::atomic<int> blocking_result { -1 }; // ワーカーが書き、UI スレッドが最後に読む
    std::thread worker;                      // join-safe / join-deadlock / update-check / blocking-readback 用

    // --- 値の確認が目的のモード(Timer の測定はしない) -------------------------------------------
    if (mode == "update-check") {
        std::atomic<bool> ran { false }, on_ui_thread { false };
        worker = std::thread([weak, &ran, &on_ui_thread, ui_thread] {
            // ワーカーから、UI スレッドで実行する関数を依頼する。lock() は、その関数の中(UI スレッド)で呼ぶ
            slint::invoke_from_event_loop([weak, &ran, &on_ui_thread, ui_thread] {
                on_ui_thread = (std::this_thread::get_id() == ui_thread);
                if (auto handle = weak.lock()) {
                    (*handle)->set_counter(100);
                    (*handle)->global<Status>().set_message("更新しました");
                    ran = true;
                }
            });
        });
        trigger.start(slint::TimerMode::SingleShot, 500ms, [&] { // 更新の依頼から 500ms 後に、UI スレッドで読み戻す
            int counter = ui->get_counter();
            std::string message(ui->global<Status>().get_message());
            std::printf("cpp mode=update-check 実行された=%d UI スレッドで実行=%d counter=%d(期待 100) message=%s(期待 更新しました) => %s\n",
                        ran.load(), on_ui_thread.load(), counter, message.c_str(),
                        (ran && on_ui_thread && counter == 100 && message == "更新しました") ? "一致" : "不一致");
            slint::quit_event_loop();
        });
        slint::run_event_loop();
        worker.join();
        return 0;
    }
    if (mode == "blocking-readback") {
        ui->set_counter(7);
        std::atomic<int> read1 { -1 }, read2 { -1 };
        std::atomic<bool> done { false };
        worker = std::thread([weak, &read1, &read2, &done] {
            // UI の値を読む(UI スレッドで実行されるまで待つ)
            read1 = slint::blocking_invoke_from_event_loop([weak] { return (*weak.lock())->get_counter(); });
            // UI の値を書く(戻り値なし版)。続けて、読み戻す
            slint::blocking_invoke_from_event_loop([weak] { (*weak.lock())->set_counter(8); });
            read2 = slint::blocking_invoke_from_event_loop([weak] { return (*weak.lock())->get_counter(); });
            done = true;
            slint::invoke_from_event_loop([] { slint::quit_event_loop(); }); // 終了は UI スレッドに頼む
        });
        watchdog(3s, "cpp mode=blocking-readback 3 秒たっても終わらなかった");
        slint::run_event_loop();
        worker.join(); // ワーカーは完了済み(done)なので、待たされない
        std::printf("cpp mode=blocking-readback 読んだ値=%d(期待 7) 書いた後に読んだ値=%d(期待 8) UI 側の値=%d(期待 8) ワーカー完了=%d => %s\n",
                    read1.load(), read2.load(), ui->get_counter(), done.load(),
                    (read1 == 7 && read2 == 8 && ui->get_counter() == 8) ? "一致" : "不一致");
        return 0;
    }
    if (mode == "join-safe") {
        std::atomic<int> v { -1 };
        worker = std::thread([weak, &v] {
            v = slint::blocking_invoke_from_event_loop([weak] { return (*weak.lock())->get_counter(); });
            slint::invoke_from_event_loop([] { slint::quit_event_loop(); }); // 終了は UI スレッドに頼み、UI スレッドは join で待たない
        });
        watchdog(3s, "cpp mode=join-safe 3 秒たっても終わらなかった");
        slint::run_event_loop(); // イベントループが回っている間は、UI スレッドは join で待たない
        worker.join();           // イベントループの外で join する。ワーカーは終わる直前
        std::printf("cpp mode=join-safe イベントループの外で join して正常に終了(counter=%d)\n", v.load());
        return 0;
    }
    if (mode == "close-early-default" || mode == "close-early-rununtilquit") {
        const bool until_quit = (mode == "close-early-rununtilquit");
        std::atomic<int> v { -1 };
        worker = std::thread([weak, &v] {
            std::this_thread::sleep_for(600ms); // ウィンドウが閉じられたあとに、UI スレッドでの処理を頼む
            v = slint::blocking_invoke_from_event_loop([weak] {
                if (auto h = weak.lock()) return (*h)->get_counter();
                return -1;
            });
            slint::invoke_from_event_loop([] { slint::quit_event_loop(); });
        });
        trigger.start(slint::TimerMode::SingleShot, 200ms, [&] { ui->hide(); }); // 利用者が先にウィンドウを閉じた状態
        watchdog(3s, "cpp mode=close-early 3 秒たっても終わらなかった(イベントループが終わり、ワーカーが待ち続けた)");
        slint::run_event_loop(until_quit ? slint::EventLoopMode::RunUntilQuit : slint::EventLoopMode::QuitOnLastWindowClosed);
        std::printf("cpp mode=%s イベントループが終了(ワーカーの結果 v=%d、-1 は未取得)。ワーカーの完了を待つ\n", mode.c_str(), v.load());
        std::fflush(stdout);
        worker.join();
        std::printf("cpp mode=%s join まで正常に終了(v=%d)\n", mode.c_str(), v.load());
        return 0;
    }
    if (mode == "join-deadlock") {
        worker = std::thread([weak] {
            std::this_thread::sleep_for(500ms); // UI スレッドが join で待ち始めてから呼ぶ
            slint::blocking_invoke_from_event_loop([weak] { return (*weak.lock())->get_counter(); });
        });
        watchdog(2s, "cpp mode=join-deadlock UI スレッドが join で待っている間に、ワーカーが blocking_invoke_from_event_loop を呼ぶと、2 秒たっても終わらなかった(デッドロック)");
        trigger.start(slint::TimerMode::SingleShot, 300ms, [&] {
            worker.join(); // UI スレッドがワーカーの終了を待つ。ワーカーは UI スレッドの実行を待つ
            std::printf("cpp mode=join-deadlock 戻ってきた(想定外)\n");
        });
        slint::run_event_loop();
        return 0;
    }

    // --- Timer の最大の間隔の測定 -----------------------------------------------------------------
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
                watchdog(1500ms, "cpp mode=ui-deadlock UI スレッドから blocking_invoke_from_event_loop を呼ぶと、1.5 秒たっても戻らなかった(デッドロック)");
                slint::blocking_invoke_from_event_loop([] { return 1; });
                std::printf("cpp mode=ui-deadlock 戻ってきた(想定外)\n");
            }
        });
    });
    slint::run_event_loop();
    return 0;
}
