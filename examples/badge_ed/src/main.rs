use std::fmt::Display;
use std::str::FromStr;
use std::{sync, time::Duration};

use derive_more::{Display, FromStr};
use enum_all_variants::AllVariants;
use image::open;
use tokio::runtime;
use velona::VelonaAppExt;
use velona::masonry::{
    self,
    core::DefaultProperties,
    core::Widget,
    imaging::peniko::{Blob, ImageBrush, ImageData, ImageSampler, color::AlphaColor},
    layout::Length,
    palette::css::{BEIGE, ORANGE, RED},
    palette::css::{BLACK, VIOLET, WHEAT, WHITE, WHITE_SMOKE},
    parley::{FontWeight, StyleProperty},
    peniko::color::Srgb,
    properties::TrackColor,
    properties::{Background, BorderColor, BorderWidth, CornerRadius, Padding},
    subwindows::SelectorMenu,
    theme::DEFAULT_SPACER_LEN,
    widgets::SelectorItem,
    widgets::{Badged, Button, Flex, Label, Selector, SizedBox, Spinner},
};
use velona::reactive::owner::{expect_context, on_cleanup};
use velona::reactive::{
    callback::{Callable, UnsyncCallback},
    computed::Memo,
    effect::Effect,
    signal::{WriteSignal, arc_signal, signal},
    traits::{Get, Read, Set, Update},
};
use velona::scoped_styling::{ApplyScopedStyles, ScopedClasses};
use velona::{
    AnyNewWidget, Builder, NewWidgetExt, WindowBuilder,
    components::{LazyImageOptions, badge_count, label, lazy_image},
    utils::memo::unsync_memo,
    widgets::{
        self, badged::NewBadgedTrait, button::NewButtonPressEventsExt, sized_box::NewSizedBoxExt,
    },
};
use velona_renderer_vello::{VelloWindowRenderer, create_wgpu_context};

struct TowaProps {
    show: UnsyncCallback<(), bool>,
}

enum ImageState {
    Loading,
    Ready(ImageBrush),
    Error(anyhow::Error),
}

impl ImageState {
    fn ready(&self) -> Option<ImageBrush> {
        if let Self::Ready(data) = self {
            Some(data.clone())
        } else {
            None
        }
    }
}

fn towa(TowaProps { show }: TowaProps) -> AnyNewWidget {
    let show = unsync_memo(move || show.run(()));
    let (base_image, set_base_image) = arc_signal(ImageState::Loading);
    let image = unsync_memo({
        let base_image = base_image.clone();
        move || base_image.read().ready().filter(|_| show.get())
    });
    // Load the towa image into another thread.
    velona::task::spawn(async move {
        match open("assets/tokoyami-towa.webp") {
            Ok(data) => {
                let data = data.into_rgba8();
                let width = data.width();
                let height = data.height();
                let mut data_buf = data.into_vec();
                data_buf.shrink_to_fit();
                set_base_image.set(ImageState::Ready(ImageBrush {
                    image: ImageData {
                        data: Blob::new(sync::Arc::new(data_buf)),
                        format: masonry::peniko::ImageFormat::Rgba8,
                        alpha_type: masonry::peniko::ImageAlphaType::Alpha,
                        width,
                        height,
                    },
                    sampler: ImageSampler::new().with_quality(masonry::peniko::ImageQuality::High),
                }));
            }
            Err(err) => {
                set_base_image.set(ImageState::Error(anyhow::Error::new(err)));
            }
        }
    });
    lazy_image(
        move || image.get(),
        LazyImageOptions {
            fallback: Some({
                let base_image = base_image.clone();

                (move || {
                    if !show.get() {
                        return SizedBox::empty().prepare().erased();
                    }
                    match *base_image.read() {
                        ImageState::Loading => {
                            SizedBox::new(Spinner::default().prepare().with_props(TrackColor {
                                inactive: VIOLET,
                                active: BLACK,
                            }))
                            .height(Length::px(50.0))
                            .width(Length::px(50.0))
                            .prepare()
                            .erased()
                        }
                        ImageState::Error(ref error) => {
                            Label::new(format!("Cannot show her webp image ;( [{error}]"))
                                .with_style(StyleProperty::FontWeight(FontWeight::new(700.0)))
                                .prepare()
                                .erased()
                        }
                        _ => SizedBox::empty().prepare().erased(),
                    }
                })
                .into()
            }),
            ..Default::default()
        }
        .into(),
    )
    .width(|| Length::px(400.0))
    .height(|| Length::px(400.0))
    .erased()
}

trait SelectableVal: Sized {
    const LABEL: &'static str;
    fn all_variants_value() -> &'static [Self];
}

fn selector<T>(set_val: WriteSignal<T>) -> AnyNewWidget
where
    T: SelectableVal + Display + FromStr + Send + Sync + 'static,
{
    Flex::row()
        .with_fixed(Label::new(format!("{}: ", T::LABEL)).prepare())
        .with_fixed_spacer(DEFAULT_SPACER_LEN)
        .with_fixed(
            SizedBox::new(
                Selector::new(
                    T::all_variants_value()
                        .iter()
                        .map(|d| d.to_string())
                        .collect(),
                )
                .prepare()
                .on_action(move |changes| {
                    if let Ok(val) = changes.selected_content.parse::<T>() {
                        set_val.set(val);
                    }
                })
                .with_props(BorderColor::new(BLACK))
                .with_props(BorderWidth::all(Length::px(3.0)))
                .with_props(CornerRadius::all(Length::px(8.0)))
                .with_props(Padding::from_vh(Length::px(4.0), Length::px(8.0)))
                .with_props(Background::Color(WHITE_SMOKE)),
            )
            .prepare(),
        )
        .main_axis_alignment(masonry::properties::types::MainAxisAlignment::Center)
        .prepare()
        .erased()
}

#[derive(Debug, Clone, Copy, Display, FromStr, AllVariants)]
enum BadgePlacement {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl From<BadgePlacement> for widgets::masonry_widgets::BadgePlacement {
    fn from(value: BadgePlacement) -> Self {
        match value {
            BadgePlacement::TopLeft => widgets::masonry_widgets::BadgePlacement::TopLeft,
            BadgePlacement::TopRight => widgets::masonry_widgets::BadgePlacement::TopRight,
            BadgePlacement::BottomLeft => widgets::masonry_widgets::BadgePlacement::BottomLeft,
            BadgePlacement::BottomRight => widgets::masonry_widgets::BadgePlacement::BottomRight,
        }
    }
}

impl SelectableVal for BadgePlacement {
    const LABEL: &'static str = "Placement";
    fn all_variants_value() -> &'static [Self] {
        BadgePlacement::all_variants()
    }
}

#[derive(Debug, Clone, Copy, Display, FromStr, AllVariants)]
enum BadgeColor {
    Beige,
    White,
    Orange,
    Red,
}

impl From<BadgeColor> for AlphaColor<Srgb> {
    fn from(value: BadgeColor) -> Self {
        match value {
            BadgeColor::Beige => BEIGE,
            BadgeColor::White => WHITE,
            BadgeColor::Orange => ORANGE,
            BadgeColor::Red => RED,
        }
    }
}

impl SelectableVal for BadgeColor {
    const LABEL: &'static str = "Badge Color";
    fn all_variants_value() -> &'static [Self] {
        BadgeColor::all_variants()
    }
}

fn main_view() -> AnyNewWidget {
    let (count, set_count) = signal(0u32);
    // We use a memo for this to avoid unnecessary rerenders
    let is_zero = Memo::new(move |_| count.get() == 0);

    let (show_towa, should_show_towa) = arc_signal(false);
    // We "remove" the towa image after 2 second
    {
        let show_towa = show_towa.clone();
        let should_show_towa = should_show_towa.clone();
        Effect::new(move || {
            let tokio_handle = expect_context::<runtime::Handle>();
            let should_show_towa = should_show_towa.clone();
            if *show_towa.read() {
                let join_h = tokio_handle.spawn(async move {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    should_show_towa.set(false);
                });
                on_cleanup(move || {
                    join_h.abort();
                });
            }
        });
    }

    let (placement, set_placement) = signal(BadgePlacement::TopRight);
    let (badge_color, set_bagde_color) = signal(BadgeColor::Beige);

    let badge_style = ScopedClasses::new(["badge"])
        .prop(Default::default(), move |_| {
            Background::Color(badge_color().into())
        })
        .prop(Default::default(), |_| {
            Padding::from_vh(Length::px(2.5), Length::px(5.0))
        })
        .prop(Default::default(), |_| BorderColor::new(BLACK))
        .prop(Default::default(), |_| BorderWidth::all(Length::px(1.0)))
        .prop(Default::default(), |_| CornerRadius::all(Length::px(3.0)));
    Flex::column()
        .main_axis_alignment(masonry::properties::types::MainAxisAlignment::Center)
        // The actual badge
        .with_fixed(
            Badged::new_optional(
                Button::new(label(move || {
                    if is_zero.get() {
                        "Click!"
                    } else {
                        "Increment!"
                    }
                }))
                .prepare()
                .on_primary(move || {
                    set_count.update(|count| *count += 1);
                })
                .with_props(Background::Color(WHEAT))
                .with_props(BorderColor::new(BLACK))
                .with_props(BorderWidth::all(Length::px(3.0)))
                .with_props(Padding::from_vh(Length::px(4.0), Length::px(8.0)))
                .with_props(CornerRadius::all(Length::px(3.0))),
                None,
            )
            .prepare()
            .badge(move || {
                if !is_zero.get() {
                    Some(
                        badge_count(move || count.get())
                            .apply(&badge_style)
                            .erased(),
                    )
                } else {
                    None
                }
            })
            .badge_placement(move || placement.get().into()),
        )
        .with_fixed_spacer(Length::px(10.0))
        // the badge placement
        .with_fixed(selector(set_placement))
        .with_fixed_spacer(Length::px(10.0))
        .with_fixed(selector(set_bagde_color))
        .with_fixed_spacer(Length::px(10.0))
        // reset button
        .with_fixed(
            // place a Neuron activiation meme here
            Button::with_text("Tokoyami Towa Reset :)")
                .prepare()
                .on_primary(move || {
                    set_count.set(0);
                    should_show_towa.set(true);
                })
                // Good luck on figuring what it is :)
                .with_props(Background::Color(AlphaColor::from_rgb8(
                    0xff_u8, 0x78_u8, 0xff_u8,
                )))
                .with_props(BorderColor::new(BLACK))
                .with_props(BorderWidth::all(Length::px(3.0)))
                .with_props(Padding::from_vh(Length::px(4.0), Length::px(8.0))),
        )
        // Towa!!!
        .with_fixed(towa(TowaProps {
            show: (move || show_towa.get()).into(),
        }))
        .prepare()
        .erased()
}

#[cfg_attr(feature = "hotpath", hotpath::main)]
fn main() {
    env_logger::init();
    let runtime = runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let g_context = create_wgpu_context(None, None);
    Builder::new(move |_| VelloWindowRenderer::new(g_context.clone()))
        .with_spawn_fn({
            let handle = runtime.handle().clone();
            move |fut| {
                handle.spawn(fut);
            }
        })
        .provide_context(runtime.handle().clone())
        .with_window(WindowBuilder::new(main_view).with_base_color(WHITE))
        .with_default_properties(default_properties())
        .build()
        .run()
        .unwrap();
}

fn default_properties() -> DefaultProperties {
    let mut p = DefaultProperties::default();
    p.insert::<SelectorMenu, _>(Background::Color(WHITE_SMOKE));
    p.insert::<SelectorMenu, _>(BorderWidth::all(Length::px(1.0)));
    p.insert::<SelectorMenu, _>(BorderColor::new(BLACK));
    p.insert::<SelectorItem, _>(Padding::from_vh(Length::px(2.5), Length::px(5.0)));
    p
}
