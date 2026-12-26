// Colors copied from gpui-component 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit).
//! The Tailwind palette, the same in every theme: `red_500()` returns the color, and
//! `.bg_red_500()`, `.text_red_500()` and `.border_red_500()` apply it.
use gpui::{Hsla, Styled, hsla};

macro_rules! palette {
    ($($color:ident, $bg:ident, $text:ident, $border:ident: $h:expr, $s:expr, $l:expr;)+) => {
        $(pub fn $color() -> Hsla {
            hsla($h / 360., $s / 100., $l / 100., 1.)
        })+

        pub trait PaletteStyled: Styled + Sized {
            $(
                fn $bg(self) -> Self {
                    self.bg($color())
                }
                fn $text(self) -> Self {
                    self.text_color($color())
                }
                fn $border(self) -> Self {
                    self.border_color($color())
                }
            )+
        }
    };
}

impl<E: Styled> PaletteStyled for E {}

// Hue from 0 to 360, saturation and lightness from 0 to 100.
palette! {
    black, bg_black, text_black, border_black: 0., 0., 0.;
    white, bg_white, text_white, border_white: 0., 0., 100.;

    slate_50, bg_slate_50, text_slate_50, border_slate_50: 210., 40., 98.;
    slate_100, bg_slate_100, text_slate_100, border_slate_100: 210., 40., 96.1;
    slate_200, bg_slate_200, text_slate_200, border_slate_200: 214.3, 31.8, 91.4;
    slate_300, bg_slate_300, text_slate_300, border_slate_300: 212.7, 26.8, 83.9;
    slate_400, bg_slate_400, text_slate_400, border_slate_400: 215., 20.2, 65.1;
    slate_500, bg_slate_500, text_slate_500, border_slate_500: 215.4, 16.3, 46.9;
    slate_600, bg_slate_600, text_slate_600, border_slate_600: 215.3, 19.3, 34.5;
    slate_700, bg_slate_700, text_slate_700, border_slate_700: 215.3, 25., 26.7;
    slate_800, bg_slate_800, text_slate_800, border_slate_800: 217.2, 32.6, 17.5;
    slate_900, bg_slate_900, text_slate_900, border_slate_900: 222.2, 47.4, 11.2;
    slate_950, bg_slate_950, text_slate_950, border_slate_950: 222.2, 84., 4.9;

    gray_50, bg_gray_50, text_gray_50, border_gray_50: 210., 20., 98.;
    gray_100, bg_gray_100, text_gray_100, border_gray_100: 220., 14.3, 95.9;
    gray_200, bg_gray_200, text_gray_200, border_gray_200: 220., 13., 91.;
    gray_300, bg_gray_300, text_gray_300, border_gray_300: 216., 12.2, 83.9;
    gray_400, bg_gray_400, text_gray_400, border_gray_400: 217.9, 10.6, 64.9;
    gray_500, bg_gray_500, text_gray_500, border_gray_500: 220., 8.9, 46.1;
    gray_600, bg_gray_600, text_gray_600, border_gray_600: 215., 13.8, 34.1;
    gray_700, bg_gray_700, text_gray_700, border_gray_700: 216.9, 19.1, 26.7;
    gray_800, bg_gray_800, text_gray_800, border_gray_800: 215., 27.9, 16.9;
    gray_900, bg_gray_900, text_gray_900, border_gray_900: 220.9, 39.3, 11.;
    gray_950, bg_gray_950, text_gray_950, border_gray_950: 224., 71.4, 4.1;

    zinc_50, bg_zinc_50, text_zinc_50, border_zinc_50: 0., 0., 98.;
    zinc_100, bg_zinc_100, text_zinc_100, border_zinc_100: 240., 4.8, 95.9;
    zinc_200, bg_zinc_200, text_zinc_200, border_zinc_200: 240., 5.9, 90.;
    zinc_300, bg_zinc_300, text_zinc_300, border_zinc_300: 240., 4.9, 83.9;
    zinc_400, bg_zinc_400, text_zinc_400, border_zinc_400: 240., 5., 64.9;
    zinc_500, bg_zinc_500, text_zinc_500, border_zinc_500: 240., 3.8, 46.1;
    zinc_600, bg_zinc_600, text_zinc_600, border_zinc_600: 240., 5.2, 33.9;
    zinc_700, bg_zinc_700, text_zinc_700, border_zinc_700: 240., 5.3, 26.1;
    zinc_800, bg_zinc_800, text_zinc_800, border_zinc_800: 240., 3.7, 15.9;
    zinc_900, bg_zinc_900, text_zinc_900, border_zinc_900: 240., 5.9, 10.;
    zinc_950, bg_zinc_950, text_zinc_950, border_zinc_950: 240., 10., 3.9;

    neutral_50, bg_neutral_50, text_neutral_50, border_neutral_50: 0., 0., 98.;
    neutral_100, bg_neutral_100, text_neutral_100, border_neutral_100: 0., 0., 96.1;
    neutral_200, bg_neutral_200, text_neutral_200, border_neutral_200: 0., 0., 89.8;
    neutral_300, bg_neutral_300, text_neutral_300, border_neutral_300: 0., 0., 83.1;
    neutral_400, bg_neutral_400, text_neutral_400, border_neutral_400: 0., 0., 63.9;
    neutral_500, bg_neutral_500, text_neutral_500, border_neutral_500: 0., 0., 45.1;
    neutral_600, bg_neutral_600, text_neutral_600, border_neutral_600: 0., 0., 32.2;
    neutral_700, bg_neutral_700, text_neutral_700, border_neutral_700: 0., 0., 25.1;
    neutral_800, bg_neutral_800, text_neutral_800, border_neutral_800: 0., 0., 14.9;
    neutral_900, bg_neutral_900, text_neutral_900, border_neutral_900: 0., 0., 9.;
    neutral_950, bg_neutral_950, text_neutral_950, border_neutral_950: 0., 0., 3.9;

    stone_50, bg_stone_50, text_stone_50, border_stone_50: 60., 9.1, 97.8;
    stone_100, bg_stone_100, text_stone_100, border_stone_100: 60., 4.8, 95.9;
    stone_200, bg_stone_200, text_stone_200, border_stone_200: 20., 5.9, 90.;
    stone_300, bg_stone_300, text_stone_300, border_stone_300: 24., 5.7, 82.9;
    stone_400, bg_stone_400, text_stone_400, border_stone_400: 24., 5.4, 63.9;
    stone_500, bg_stone_500, text_stone_500, border_stone_500: 25., 5.3, 44.7;
    stone_600, bg_stone_600, text_stone_600, border_stone_600: 33.3, 5.5, 32.4;
    stone_700, bg_stone_700, text_stone_700, border_stone_700: 30., 6.3, 25.1;
    stone_800, bg_stone_800, text_stone_800, border_stone_800: 12., 6.5, 15.1;
    stone_900, bg_stone_900, text_stone_900, border_stone_900: 24., 9.8, 10.;
    stone_950, bg_stone_950, text_stone_950, border_stone_950: 20., 14.3, 4.1;

    red_50, bg_red_50, text_red_50, border_red_50: 0., 85.7, 97.3;
    red_100, bg_red_100, text_red_100, border_red_100: 0., 93.3, 94.1;
    red_200, bg_red_200, text_red_200, border_red_200: 0., 96.3, 89.4;
    red_300, bg_red_300, text_red_300, border_red_300: 0., 93.5, 81.8;
    red_400, bg_red_400, text_red_400, border_red_400: 0., 90.6, 70.8;
    red_500, bg_red_500, text_red_500, border_red_500: 0., 84.2, 60.2;
    red_600, bg_red_600, text_red_600, border_red_600: 0., 72.2, 50.6;
    red_700, bg_red_700, text_red_700, border_red_700: 0., 73.7, 41.8;
    red_800, bg_red_800, text_red_800, border_red_800: 0., 70., 35.3;
    red_900, bg_red_900, text_red_900, border_red_900: 0., 62.8, 30.6;
    red_950, bg_red_950, text_red_950, border_red_950: 0., 74.7, 15.5;

    orange_50, bg_orange_50, text_orange_50, border_orange_50: 33.3, 100., 96.5;
    orange_100, bg_orange_100, text_orange_100, border_orange_100: 34.3, 100., 91.8;
    orange_200, bg_orange_200, text_orange_200, border_orange_200: 32.1, 97.7, 83.1;
    orange_300, bg_orange_300, text_orange_300, border_orange_300: 30.7, 97.2, 72.4;
    orange_400, bg_orange_400, text_orange_400, border_orange_400: 27., 96., 61.;
    orange_500, bg_orange_500, text_orange_500, border_orange_500: 24.6, 95., 53.1;
    orange_600, bg_orange_600, text_orange_600, border_orange_600: 20.5, 90.2, 48.2;
    orange_700, bg_orange_700, text_orange_700, border_orange_700: 17.5, 88.3, 40.4;
    orange_800, bg_orange_800, text_orange_800, border_orange_800: 15., 79.1, 33.7;
    orange_900, bg_orange_900, text_orange_900, border_orange_900: 15.3, 74.6, 27.8;
    orange_950, bg_orange_950, text_orange_950, border_orange_950: 13., 81.1, 14.5;

    amber_50, bg_amber_50, text_amber_50, border_amber_50: 48., 100., 96.1;
    amber_100, bg_amber_100, text_amber_100, border_amber_100: 48., 96.5, 88.8;
    amber_200, bg_amber_200, text_amber_200, border_amber_200: 48., 96.6, 76.7;
    amber_300, bg_amber_300, text_amber_300, border_amber_300: 45.9, 96.7, 64.5;
    amber_400, bg_amber_400, text_amber_400, border_amber_400: 43.3, 96.4, 56.3;
    amber_500, bg_amber_500, text_amber_500, border_amber_500: 37.7, 92.1, 50.2;
    amber_600, bg_amber_600, text_amber_600, border_amber_600: 32.1, 94.6, 43.7;
    amber_700, bg_amber_700, text_amber_700, border_amber_700: 26., 90.5, 37.1;
    amber_800, bg_amber_800, text_amber_800, border_amber_800: 22.7, 82.5, 31.4;
    amber_900, bg_amber_900, text_amber_900, border_amber_900: 21.7, 77.8, 26.5;
    amber_950, bg_amber_950, text_amber_950, border_amber_950: 20.9, 91.7, 14.1;

    yellow_50, bg_yellow_50, text_yellow_50, border_yellow_50: 54.5, 91.7, 95.3;
    yellow_100, bg_yellow_100, text_yellow_100, border_yellow_100: 54.9, 96.7, 88.;
    yellow_200, bg_yellow_200, text_yellow_200, border_yellow_200: 52.8, 98.3, 76.9;
    yellow_300, bg_yellow_300, text_yellow_300, border_yellow_300: 50.4, 97.8, 63.5;
    yellow_400, bg_yellow_400, text_yellow_400, border_yellow_400: 47.9, 95.8, 53.1;
    yellow_500, bg_yellow_500, text_yellow_500, border_yellow_500: 45.4, 93.4, 47.5;
    yellow_600, bg_yellow_600, text_yellow_600, border_yellow_600: 40.6, 96.1, 40.4;
    yellow_700, bg_yellow_700, text_yellow_700, border_yellow_700: 35.5, 91.7, 32.9;
    yellow_800, bg_yellow_800, text_yellow_800, border_yellow_800: 31.8, 81., 28.8;
    yellow_900, bg_yellow_900, text_yellow_900, border_yellow_900: 28.4, 72.5, 25.7;
    yellow_950, bg_yellow_950, text_yellow_950, border_yellow_950: 26., 83.3, 14.1;

    lime_50, bg_lime_50, text_lime_50, border_lime_50: 78.3, 92., 95.1;
    lime_100, bg_lime_100, text_lime_100, border_lime_100: 79.6, 89.1, 89.2;
    lime_200, bg_lime_200, text_lime_200, border_lime_200: 80.9, 88.5, 79.6;
    lime_300, bg_lime_300, text_lime_300, border_lime_300: 82., 84.5, 67.1;
    lime_400, bg_lime_400, text_lime_400, border_lime_400: 82.7, 78., 55.5;
    lime_500, bg_lime_500, text_lime_500, border_lime_500: 83.7, 80.5, 44.3;
    lime_600, bg_lime_600, text_lime_600, border_lime_600: 84.8, 85.2, 34.5;
    lime_700, bg_lime_700, text_lime_700, border_lime_700: 85.9, 78.4, 27.3;
    lime_800, bg_lime_800, text_lime_800, border_lime_800: 86.3, 69., 22.7;
    lime_900, bg_lime_900, text_lime_900, border_lime_900: 87.6, 61.2, 20.2;
    lime_950, bg_lime_950, text_lime_950, border_lime_950: 89.3, 80.4, 10.;

    green_50, bg_green_50, text_green_50, border_green_50: 138.5, 76.5, 96.7;
    green_100, bg_green_100, text_green_100, border_green_100: 140.6, 84.2, 92.5;
    green_200, bg_green_200, text_green_200, border_green_200: 141., 78.9, 85.1;
    green_300, bg_green_300, text_green_300, border_green_300: 141.7, 76.6, 73.1;
    green_400, bg_green_400, text_green_400, border_green_400: 141.9, 69.2, 58.;
    green_500, bg_green_500, text_green_500, border_green_500: 142.1, 70.6, 45.3;
    green_600, bg_green_600, text_green_600, border_green_600: 142.1, 76.2, 36.3;
    green_700, bg_green_700, text_green_700, border_green_700: 142.4, 71.8, 29.2;
    green_800, bg_green_800, text_green_800, border_green_800: 142.8, 64.2, 24.1;
    green_900, bg_green_900, text_green_900, border_green_900: 143.8, 61.2, 20.2;
    green_950, bg_green_950, text_green_950, border_green_950: 144.9, 80.4, 10.;

    emerald_50, bg_emerald_50, text_emerald_50, border_emerald_50: 151.8, 81., 95.9;
    emerald_100, bg_emerald_100, text_emerald_100, border_emerald_100: 149.3, 80.4, 90.;
    emerald_200, bg_emerald_200, text_emerald_200, border_emerald_200: 152.4, 76., 80.4;
    emerald_300, bg_emerald_300, text_emerald_300, border_emerald_300: 156.2, 71.6, 66.9;
    emerald_400, bg_emerald_400, text_emerald_400, border_emerald_400: 158.1, 64.4, 51.6;
    emerald_500, bg_emerald_500, text_emerald_500, border_emerald_500: 160.1, 84.1, 39.4;
    emerald_600, bg_emerald_600, text_emerald_600, border_emerald_600: 161.4, 93.5, 30.4;
    emerald_700, bg_emerald_700, text_emerald_700, border_emerald_700: 162.9, 93.5, 24.3;
    emerald_800, bg_emerald_800, text_emerald_800, border_emerald_800: 163.1, 88.1, 19.8;
    emerald_900, bg_emerald_900, text_emerald_900, border_emerald_900: 164.2, 85.7, 16.5;
    emerald_950, bg_emerald_950, text_emerald_950, border_emerald_950: 165.7, 91.3, 9.;

    teal_50, bg_teal_50, text_teal_50, border_teal_50: 166.2, 76.5, 96.7;
    teal_100, bg_teal_100, text_teal_100, border_teal_100: 167.2, 85.5, 89.2;
    teal_200, bg_teal_200, text_teal_200, border_teal_200: 168.4, 83.8, 78.2;
    teal_300, bg_teal_300, text_teal_300, border_teal_300: 170.6, 76.9, 64.3;
    teal_400, bg_teal_400, text_teal_400, border_teal_400: 172.5, 66., 50.4;
    teal_500, bg_teal_500, text_teal_500, border_teal_500: 173.4, 80.4, 40.;
    teal_600, bg_teal_600, text_teal_600, border_teal_600: 174.7, 83.9, 31.6;
    teal_700, bg_teal_700, text_teal_700, border_teal_700: 175.3, 77.4, 26.1;
    teal_800, bg_teal_800, text_teal_800, border_teal_800: 176.1, 69.4, 21.8;
    teal_900, bg_teal_900, text_teal_900, border_teal_900: 175.9, 60.8, 19.;
    teal_950, bg_teal_950, text_teal_950, border_teal_950: 178.6, 84.3, 10.;

    cyan_50, bg_cyan_50, text_cyan_50, border_cyan_50: 183.2, 100., 96.3;
    cyan_100, bg_cyan_100, text_cyan_100, border_cyan_100: 185.1, 95.9, 90.4;
    cyan_200, bg_cyan_200, text_cyan_200, border_cyan_200: 186.2, 93.5, 81.8;
    cyan_300, bg_cyan_300, text_cyan_300, border_cyan_300: 187., 92.4, 69.;
    cyan_400, bg_cyan_400, text_cyan_400, border_cyan_400: 187.9, 85.7, 53.3;
    cyan_500, bg_cyan_500, text_cyan_500, border_cyan_500: 188.7, 94.5, 42.7;
    cyan_600, bg_cyan_600, text_cyan_600, border_cyan_600: 191.6, 91.4, 36.5;
    cyan_700, bg_cyan_700, text_cyan_700, border_cyan_700: 192.9, 82.3, 31.;
    cyan_800, bg_cyan_800, text_cyan_800, border_cyan_800: 194.4, 69.6, 27.1;
    cyan_900, bg_cyan_900, text_cyan_900, border_cyan_900: 196.4, 63.6, 23.7;
    cyan_950, bg_cyan_950, text_cyan_950, border_cyan_950: 197., 78.9, 14.9;

    sky_50, bg_sky_50, text_sky_50, border_sky_50: 204., 100., 97.1;
    sky_100, bg_sky_100, text_sky_100, border_sky_100: 204., 93.8, 93.7;
    sky_200, bg_sky_200, text_sky_200, border_sky_200: 200.6, 94.4, 86.1;
    sky_300, bg_sky_300, text_sky_300, border_sky_300: 199.4, 95.5, 73.9;
    sky_400, bg_sky_400, text_sky_400, border_sky_400: 198.4, 93.2, 59.6;
    sky_500, bg_sky_500, text_sky_500, border_sky_500: 198.6, 88.7, 48.4;
    sky_600, bg_sky_600, text_sky_600, border_sky_600: 200.4, 98., 39.4;
    sky_700, bg_sky_700, text_sky_700, border_sky_700: 201.3, 96.3, 32.2;
    sky_800, bg_sky_800, text_sky_800, border_sky_800: 201., 90., 27.5;
    sky_900, bg_sky_900, text_sky_900, border_sky_900: 202., 80.3, 23.9;
    sky_950, bg_sky_950, text_sky_950, border_sky_950: 204., 80.2, 15.9;

    blue_50, bg_blue_50, text_blue_50, border_blue_50: 213.8, 100., 96.9;
    blue_100, bg_blue_100, text_blue_100, border_blue_100: 214.3, 94.6, 92.7;
    blue_200, bg_blue_200, text_blue_200, border_blue_200: 213.3, 96.9, 87.3;
    blue_300, bg_blue_300, text_blue_300, border_blue_300: 211.7, 96.4, 78.4;
    blue_400, bg_blue_400, text_blue_400, border_blue_400: 213.1, 93.9, 67.8;
    blue_500, bg_blue_500, text_blue_500, border_blue_500: 217.2, 91.2, 59.8;
    blue_600, bg_blue_600, text_blue_600, border_blue_600: 221.2, 83.2, 53.3;
    blue_700, bg_blue_700, text_blue_700, border_blue_700: 224.3, 76.3, 48.;
    blue_800, bg_blue_800, text_blue_800, border_blue_800: 225.9, 70.7, 40.2;
    blue_900, bg_blue_900, text_blue_900, border_blue_900: 224.4, 64.3, 32.9;
    blue_950, bg_blue_950, text_blue_950, border_blue_950: 226.2, 57., 21.;

    indigo_50, bg_indigo_50, text_indigo_50, border_indigo_50: 225.9, 100., 96.7;
    indigo_100, bg_indigo_100, text_indigo_100, border_indigo_100: 226.5, 100., 93.9;
    indigo_200, bg_indigo_200, text_indigo_200, border_indigo_200: 228., 96.5, 88.8;
    indigo_300, bg_indigo_300, text_indigo_300, border_indigo_300: 229.7, 93.5, 81.8;
    indigo_400, bg_indigo_400, text_indigo_400, border_indigo_400: 234.5, 89.5, 73.9;
    indigo_500, bg_indigo_500, text_indigo_500, border_indigo_500: 238.7, 83.5, 66.7;
    indigo_600, bg_indigo_600, text_indigo_600, border_indigo_600: 243.4, 75.4, 58.6;
    indigo_700, bg_indigo_700, text_indigo_700, border_indigo_700: 244.5, 57.9, 50.6;
    indigo_800, bg_indigo_800, text_indigo_800, border_indigo_800: 243.7, 54.5, 41.4;
    indigo_900, bg_indigo_900, text_indigo_900, border_indigo_900: 242.2, 47.4, 34.3;
    indigo_950, bg_indigo_950, text_indigo_950, border_indigo_950: 243.8, 47.1, 20.;

    violet_50, bg_violet_50, text_violet_50, border_violet_50: 250., 100., 97.6;
    violet_100, bg_violet_100, text_violet_100, border_violet_100: 251.4, 91.3, 95.5;
    violet_200, bg_violet_200, text_violet_200, border_violet_200: 250.5, 95.2, 91.8;
    violet_300, bg_violet_300, text_violet_300, border_violet_300: 252.5, 94.7, 85.1;
    violet_400, bg_violet_400, text_violet_400, border_violet_400: 255.1, 91.7, 76.3;
    violet_500, bg_violet_500, text_violet_500, border_violet_500: 258.3, 89.5, 66.3;
    violet_600, bg_violet_600, text_violet_600, border_violet_600: 262.1, 83.3, 57.8;
    violet_700, bg_violet_700, text_violet_700, border_violet_700: 263.4, 70., 50.4;
    violet_800, bg_violet_800, text_violet_800, border_violet_800: 263.4, 69.3, 42.2;
    violet_900, bg_violet_900, text_violet_900, border_violet_900: 263.5, 67.4, 34.9;
    violet_950, bg_violet_950, text_violet_950, border_violet_950: 261.2, 72.6, 22.9;

    purple_50, bg_purple_50, text_purple_50, border_purple_50: 270., 100., 98.;
    purple_100, bg_purple_100, text_purple_100, border_purple_100: 268.7, 100., 95.5;
    purple_200, bg_purple_200, text_purple_200, border_purple_200: 268.6, 100., 91.8;
    purple_300, bg_purple_300, text_purple_300, border_purple_300: 269.2, 97.4, 85.1;
    purple_400, bg_purple_400, text_purple_400, border_purple_400: 270., 95.2, 75.3;
    purple_500, bg_purple_500, text_purple_500, border_purple_500: 270.7, 91., 65.1;
    purple_600, bg_purple_600, text_purple_600, border_purple_600: 271.5, 81.3, 55.9;
    purple_700, bg_purple_700, text_purple_700, border_purple_700: 272.1, 71.7, 47.1;
    purple_800, bg_purple_800, text_purple_800, border_purple_800: 272.9, 67.2, 39.4;
    purple_900, bg_purple_900, text_purple_900, border_purple_900: 273.6, 65.6, 32.;
    purple_950, bg_purple_950, text_purple_950, border_purple_950: 273.5, 86.9, 21.;

    fuchsia_50, bg_fuchsia_50, text_fuchsia_50, border_fuchsia_50: 289.1, 100., 97.8;
    fuchsia_100, bg_fuchsia_100, text_fuchsia_100, border_fuchsia_100: 287., 100., 95.5;
    fuchsia_200, bg_fuchsia_200, text_fuchsia_200, border_fuchsia_200: 288.3, 95.8, 90.6;
    fuchsia_300, bg_fuchsia_300, text_fuchsia_300, border_fuchsia_300: 291.1, 93.1, 82.9;
    fuchsia_400, bg_fuchsia_400, text_fuchsia_400, border_fuchsia_400: 292., 91.4, 72.5;
    fuchsia_500, bg_fuchsia_500, text_fuchsia_500, border_fuchsia_500: 292.2, 84.1, 60.6;
    fuchsia_600, bg_fuchsia_600, text_fuchsia_600, border_fuchsia_600: 293.4, 69.5, 48.8;
    fuchsia_700, bg_fuchsia_700, text_fuchsia_700, border_fuchsia_700: 294.7, 72.4, 39.8;
    fuchsia_800, bg_fuchsia_800, text_fuchsia_800, border_fuchsia_800: 295.4, 70.2, 32.9;
    fuchsia_900, bg_fuchsia_900, text_fuchsia_900, border_fuchsia_900: 296.7, 63.6, 28.;
    fuchsia_950, bg_fuchsia_950, text_fuchsia_950, border_fuchsia_950: 296.8, 90.2, 16.1;

    pink_50, bg_pink_50, text_pink_50, border_pink_50: 327.3, 73.3, 97.1;
    pink_100, bg_pink_100, text_pink_100, border_pink_100: 325.7, 77.8, 94.7;
    pink_200, bg_pink_200, text_pink_200, border_pink_200: 325.9, 84.6, 89.8;
    pink_300, bg_pink_300, text_pink_300, border_pink_300: 327.4, 87.1, 81.8;
    pink_400, bg_pink_400, text_pink_400, border_pink_400: 328.6, 85.5, 70.2;
    pink_500, bg_pink_500, text_pink_500, border_pink_500: 330.4, 81.2, 60.4;
    pink_600, bg_pink_600, text_pink_600, border_pink_600: 333.3, 71.4, 50.6;
    pink_700, bg_pink_700, text_pink_700, border_pink_700: 335.1, 77.6, 42.;
    pink_800, bg_pink_800, text_pink_800, border_pink_800: 335.8, 74.4, 35.3;
    pink_900, bg_pink_900, text_pink_900, border_pink_900: 335.9, 69., 30.4;
    pink_950, bg_pink_950, text_pink_950, border_pink_950: 336.2, 83.9, 17.1;

    rose_50, bg_rose_50, text_rose_50, border_rose_50: 355.7, 100., 97.3;
    rose_100, bg_rose_100, text_rose_100, border_rose_100: 355.6, 100., 94.7;
    rose_200, bg_rose_200, text_rose_200, border_rose_200: 352.7, 96.1, 90.;
    rose_300, bg_rose_300, text_rose_300, border_rose_300: 352.6, 95.7, 81.8;
    rose_400, bg_rose_400, text_rose_400, border_rose_400: 351.3, 94.5, 71.4;
    rose_500, bg_rose_500, text_rose_500, border_rose_500: 349.7, 89.2, 60.2;
    rose_600, bg_rose_600, text_rose_600, border_rose_600: 346.8, 77.2, 49.8;
    rose_700, bg_rose_700, text_rose_700, border_rose_700: 345.3, 82.7, 40.8;
    rose_800, bg_rose_800, text_rose_800, border_rose_800: 343.4, 79.7, 34.7;
    rose_900, bg_rose_900, text_rose_900, border_rose_900: 341.5, 75.5, 30.4;
    rose_950, bg_rose_950, text_rose_950, border_rose_950: 343.1, 87.7, 15.9;
}
