// コールバックのラムダが、強い参照(ComponentHandle)を持つと、コンポーネントが解放されなくなるかを確かめる。
// 使い方: cycle_demo <strong|weak>
#include "main.h"

#include <cstdio>
#include <string>

int main(int argc, char **argv)
{
    std::string mode = argc > 1 ? argv[1] : "weak";
    slint::ComponentWeakHandle<AppWindow> observer; // 解放されたかを見るためだけの弱い参照
    {
        auto ui = AppWindow::create();
        observer = slint::ComponentWeakHandle<AppWindow>(ui);
        if (mode == "strong") {
            // 悪い例: コールバックが、強い参照のコピーを持つ(コンポーネントがコールバックを持ち、コールバックがコンポーネントを持つ)
            ui->on_request_increase_value([ui] { ui->set_counter(ui->get_counter() + 1); });
        } else {
            slint::ComponentWeakHandle<AppWindow> weak(ui);
            ui->on_request_increase_value([weak] {
                if (auto handle = weak.lock()) (*handle)->set_counter((*handle)->get_counter() + 1);
            });
        }
    } // ここで、最後の(自分が持つ)強い参照を手放す
    std::printf("cpp cycle=%s 強い参照を手放した後に、コンポーネントが残っているか: %s\n", mode.c_str(),
                observer.lock().has_value() ? "残っている(解放されていない)" : "解放された");
    return 0;
}
