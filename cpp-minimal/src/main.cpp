#include "main.h" // slint_target_sources が生成する(ui/main.slint から)

#include <memory>

int main()
{
    auto ui = AppWindow::create();

    // Model は C++ 側が持つ。UI スレッドの中で更新する
    auto model = std::make_shared<slint::VectorModel<Reading>>();
    model->push_back(Reading { "temp", 21 });
    ui->set_readings(model);

    // コールバックに強い参照(ComponentHandle)を持たせると、参照が循環して解放されない可能性がある。弱い参照を使う
    slint::ComponentWeakHandle<AppWindow> weak(ui);
    ui->on_request_increase_value([weak] {
        if (auto handle = weak.lock()) {
            auto &w = *handle;
            w->set_counter(w->get_counter() + 1);
        }
    });
    ui->global<Status>().set_message("起動しました");
    ui->run();
    return 0;
}
