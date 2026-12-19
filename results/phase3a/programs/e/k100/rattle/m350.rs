pub fn mix_350(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(367);
    acc = helper_350_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6950);
    acc = helper_350_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6951);
    acc = helper_350_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6952);
    acc = helper_350_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6953);
    acc = helper_350_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6954);
    acc = helper_350_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6955);
    acc = helper_350_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6956);
    acc = helper_350_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6957);
    acc = helper_350_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6958);
    acc = helper_350_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6959);
    acc = helper_350_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6960);
    acc = helper_350_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6961);
    acc = helper_350_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6962);
    acc = helper_350_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6963);
    acc = helper_350_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6964);
    acc = helper_350_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6965);
    acc = helper_350_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6966);
    acc = helper_350_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6967);
    acc = helper_350_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6968);
    acc = helper_350_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6969);
    acc = helper_350_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6970);
    acc = helper_350_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6971);
    acc = helper_350_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6972);
    acc = helper_350_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6973);
    acc = helper_350_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6974);
    acc = helper_350_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6975);
    acc = helper_350_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6976);
    acc = helper_350_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6977);
    acc = helper_350_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6978);
    acc = helper_350_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6979);
    acc = helper_350_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6980);
    acc = helper_350_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6981);
    acc = helper_350_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6982);
    acc = helper_350_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6983);
    acc = helper_350_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6984);
    acc = helper_350_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6985);
    acc
}

pub fn helper_350_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(350);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10850)
}

pub fn helper_350_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(351);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10851)
}

pub fn helper_350_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(352);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10852)
}

pub fn helper_350_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(353);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10853)
}

pub fn helper_350_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(354);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10854)
}

pub fn helper_350_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(355);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10855)
}

pub fn helper_350_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(356);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10856)
}

pub fn helper_350_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(357);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10857)
}

pub fn helper_350_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(358);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10858)
}

pub fn helper_350_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(359);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10859)
}

pub fn helper_350_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(360);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10860)
}

pub fn helper_350_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(361);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10861)
}

pub fn helper_350_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(362);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10862)
}

pub fn helper_350_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(363);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10863)
}

pub fn helper_350_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(364);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10864)
}

pub fn helper_350_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(365);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10865)
}

pub fn helper_350_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(366);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10866)
}

pub fn helper_350_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(367);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10867)
}

pub fn helper_350_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(368);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10868)
}

pub fn helper_350_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(369);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10869)
}

pub fn helper_350_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(370);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10870)
}

pub fn helper_350_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(371);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10871)
}

pub fn helper_350_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(372);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10872)
}

pub fn helper_350_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(373);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10873)
}

pub fn helper_350_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(374);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10874)
}

pub fn helper_350_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(375);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10875)
}

pub fn helper_350_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(376);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10876)
}

pub fn helper_350_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(377);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10877)
}

pub fn helper_350_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(378);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10878)
}

pub fn helper_350_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(379);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10879)
}

pub fn helper_350_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(380);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10880)
}

pub fn helper_350_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(381);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10881)
}

pub fn helper_350_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(382);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10882)
}

pub fn helper_350_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(383);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10883)
}

pub fn helper_350_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(384);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10884)
}

pub fn helper_350_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(385);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10885)
}
