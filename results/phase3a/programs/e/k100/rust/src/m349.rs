pub fn mix_349(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(366);
    acc = helper_349_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6933);
    acc = helper_349_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6934);
    acc = helper_349_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6935);
    acc = helper_349_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6936);
    acc = helper_349_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6937);
    acc = helper_349_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6938);
    acc = helper_349_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6939);
    acc = helper_349_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6940);
    acc = helper_349_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6941);
    acc = helper_349_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6942);
    acc = helper_349_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6943);
    acc = helper_349_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6944);
    acc = helper_349_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6945);
    acc = helper_349_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6946);
    acc = helper_349_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6947);
    acc = helper_349_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6948);
    acc = helper_349_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6949);
    acc = helper_349_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6950);
    acc = helper_349_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6951);
    acc = helper_349_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6952);
    acc = helper_349_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6953);
    acc = helper_349_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6954);
    acc = helper_349_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6955);
    acc = helper_349_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6956);
    acc = helper_349_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6957);
    acc = helper_349_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6958);
    acc = helper_349_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6959);
    acc = helper_349_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6960);
    acc = helper_349_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6961);
    acc = helper_349_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6962);
    acc = helper_349_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6963);
    acc = helper_349_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6964);
    acc = helper_349_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6965);
    acc = helper_349_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6966);
    acc = helper_349_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6967);
    acc = helper_349_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6968);
    acc
}

pub fn helper_349_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(349);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10819)
}

pub fn helper_349_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(350);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10820)
}

pub fn helper_349_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(351);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10821)
}

pub fn helper_349_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(352);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10822)
}

pub fn helper_349_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(353);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10823)
}

pub fn helper_349_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(354);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10824)
}

pub fn helper_349_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(355);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10825)
}

pub fn helper_349_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(356);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10826)
}

pub fn helper_349_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(357);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10827)
}

pub fn helper_349_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(358);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10828)
}

pub fn helper_349_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(359);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10829)
}

pub fn helper_349_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(360);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10830)
}

pub fn helper_349_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(361);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10831)
}

pub fn helper_349_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(362);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10832)
}

pub fn helper_349_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(363);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10833)
}

pub fn helper_349_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(364);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10834)
}

pub fn helper_349_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(365);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10835)
}

pub fn helper_349_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(366);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10836)
}

pub fn helper_349_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(367);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10837)
}

pub fn helper_349_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(368);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10838)
}

pub fn helper_349_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(369);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10839)
}

pub fn helper_349_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(370);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10840)
}

pub fn helper_349_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(371);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10841)
}

pub fn helper_349_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(372);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10842)
}

pub fn helper_349_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(373);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10843)
}

pub fn helper_349_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(374);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10844)
}

pub fn helper_349_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(375);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10845)
}

pub fn helper_349_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(376);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10846)
}

pub fn helper_349_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(377);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10847)
}

pub fn helper_349_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(378);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10848)
}

pub fn helper_349_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(379);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10849)
}

pub fn helper_349_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(380);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10850)
}

pub fn helper_349_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(381);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10851)
}

pub fn helper_349_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(382);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10852)
}

pub fn helper_349_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(383);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10853)
}

pub fn helper_349_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(384);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10854)
}
