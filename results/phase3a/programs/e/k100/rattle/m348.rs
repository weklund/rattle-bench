pub fn mix_348(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(365);
    acc = helper_348_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6916);
    acc = helper_348_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6917);
    acc = helper_348_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6918);
    acc = helper_348_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6919);
    acc = helper_348_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6920);
    acc = helper_348_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6921);
    acc = helper_348_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6922);
    acc = helper_348_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6923);
    acc = helper_348_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6924);
    acc = helper_348_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6925);
    acc = helper_348_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6926);
    acc = helper_348_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6927);
    acc = helper_348_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6928);
    acc = helper_348_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6929);
    acc = helper_348_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6930);
    acc = helper_348_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6931);
    acc = helper_348_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6932);
    acc = helper_348_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6933);
    acc = helper_348_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6934);
    acc = helper_348_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6935);
    acc = helper_348_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6936);
    acc = helper_348_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6937);
    acc = helper_348_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6938);
    acc = helper_348_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6939);
    acc = helper_348_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6940);
    acc = helper_348_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6941);
    acc = helper_348_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6942);
    acc = helper_348_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6943);
    acc = helper_348_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6944);
    acc = helper_348_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6945);
    acc = helper_348_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6946);
    acc = helper_348_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6947);
    acc = helper_348_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6948);
    acc = helper_348_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6949);
    acc = helper_348_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6950);
    acc = helper_348_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6951);
    acc
}

pub fn helper_348_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(348);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10788)
}

pub fn helper_348_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(349);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10789)
}

pub fn helper_348_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(350);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10790)
}

pub fn helper_348_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(351);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10791)
}

pub fn helper_348_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(352);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10792)
}

pub fn helper_348_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(353);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10793)
}

pub fn helper_348_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(354);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10794)
}

pub fn helper_348_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(355);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10795)
}

pub fn helper_348_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(356);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10796)
}

pub fn helper_348_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(357);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10797)
}

pub fn helper_348_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(358);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10798)
}

pub fn helper_348_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(359);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10799)
}

pub fn helper_348_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(360);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10800)
}

pub fn helper_348_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(361);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10801)
}

pub fn helper_348_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(362);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10802)
}

pub fn helper_348_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(363);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10803)
}

pub fn helper_348_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(364);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10804)
}

pub fn helper_348_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(365);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10805)
}

pub fn helper_348_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(366);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10806)
}

pub fn helper_348_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(367);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10807)
}

pub fn helper_348_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(368);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10808)
}

pub fn helper_348_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(369);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10809)
}

pub fn helper_348_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(370);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10810)
}

pub fn helper_348_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(371);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10811)
}

pub fn helper_348_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(372);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10812)
}

pub fn helper_348_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(373);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10813)
}

pub fn helper_348_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(374);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10814)
}

pub fn helper_348_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(375);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10815)
}

pub fn helper_348_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(376);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10816)
}

pub fn helper_348_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(377);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10817)
}

pub fn helper_348_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(378);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10818)
}

pub fn helper_348_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(379);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10819)
}

pub fn helper_348_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(380);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10820)
}

pub fn helper_348_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(381);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10821)
}

pub fn helper_348_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(382);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10822)
}

pub fn helper_348_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(383);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10823)
}
