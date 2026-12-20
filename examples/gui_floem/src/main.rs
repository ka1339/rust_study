use floem::prelude::*;

fn main() {
    floem::launch(counter_view);
}

fn counter_view() -> impl IntoView {
    let mut counter = RwSignal::new(0);

    v_stack((
        label(|| "Floem 반응형 카운터"),
        h_stack((
            button("-").action(move || counter -= 1),
            label(move || format!("카운트: {counter}")),
            button("+").action(move || counter += 1),
        ))
        .style(|style| style.items_center().gap(12)),
    ))
    .style(|style| style.size_full().items_center().justify_center().gap(16))
}
