pub fn mix_347(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(364);
    acc = helper_347_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6899);
    acc = helper_347_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6900);
    acc = helper_347_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6901);
    acc = helper_347_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6902);
    acc = helper_347_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6903);
    acc = helper_347_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6904);
    acc = helper_347_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6905);
    acc = helper_347_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6906);
    acc = helper_347_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6907);
    acc = helper_347_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6908);
    acc = helper_347_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6909);
    acc = helper_347_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6910);
    acc = helper_347_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6911);
    acc = helper_347_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6912);
    acc = helper_347_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6913);
    acc = helper_347_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6914);
    acc = helper_347_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6915);
    acc = helper_347_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6916);
    acc = helper_347_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6917);
    acc = helper_347_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6918);
    acc = helper_347_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6919);
    acc = helper_347_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6920);
    acc = helper_347_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6921);
    acc = helper_347_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6922);
    acc = helper_347_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6923);
    acc = helper_347_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6924);
    acc = helper_347_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6925);
    acc = helper_347_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6926);
    acc = helper_347_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6927);
    acc = helper_347_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6928);
    acc = helper_347_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6929);
    acc = helper_347_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6930);
    acc = helper_347_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6931);
    acc = helper_347_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6932);
    acc = helper_347_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6933);
    acc = helper_347_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6934);
    acc
}

pub fn helper_347_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(347);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10757)
}

pub fn helper_347_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(348);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10758)
}

pub fn helper_347_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(349);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10759)
}

pub fn helper_347_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(350);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10760)
}

pub fn helper_347_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(351);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10761)
}

pub fn helper_347_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(352);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10762)
}

pub fn helper_347_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(353);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10763)
}

pub fn helper_347_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(354);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10764)
}

pub fn helper_347_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(355);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10765)
}

pub fn helper_347_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(356);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10766)
}

pub fn helper_347_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(357);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10767)
}

pub fn helper_347_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(358);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10768)
}

pub fn helper_347_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(359);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10769)
}

pub fn helper_347_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(360);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10770)
}

pub fn helper_347_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(361);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10771)
}

pub fn helper_347_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(362);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10772)
}

pub fn helper_347_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(363);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10773)
}

pub fn helper_347_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(364);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10774)
}

pub fn helper_347_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(365);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10775)
}

pub fn helper_347_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(366);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10776)
}

pub fn helper_347_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(367);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10777)
}

pub fn helper_347_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(368);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10778)
}

pub fn helper_347_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(369);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10779)
}

pub fn helper_347_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(370);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10780)
}

pub fn helper_347_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(371);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10781)
}

pub fn helper_347_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(372);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10782)
}

pub fn helper_347_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(373);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10783)
}

pub fn helper_347_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(374);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10784)
}

pub fn helper_347_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(375);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10785)
}

pub fn helper_347_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(376);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10786)
}

pub fn helper_347_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(377);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10787)
}

pub fn helper_347_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(378);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10788)
}

pub fn helper_347_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(379);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10789)
}

pub fn helper_347_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(380);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10790)
}

pub fn helper_347_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(381);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10791)
}

pub fn helper_347_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(382);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10792)
}
