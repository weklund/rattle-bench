pub fn mix_351(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(368);
    acc = helper_351_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6967);
    acc = helper_351_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6968);
    acc = helper_351_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6969);
    acc = helper_351_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6970);
    acc = helper_351_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6971);
    acc = helper_351_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6972);
    acc = helper_351_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6973);
    acc = helper_351_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6974);
    acc = helper_351_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6975);
    acc = helper_351_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6976);
    acc = helper_351_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6977);
    acc = helper_351_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6978);
    acc = helper_351_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6979);
    acc = helper_351_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6980);
    acc = helper_351_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6981);
    acc = helper_351_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6982);
    acc = helper_351_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6983);
    acc = helper_351_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6984);
    acc = helper_351_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6985);
    acc = helper_351_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6986);
    acc = helper_351_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6987);
    acc = helper_351_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6988);
    acc = helper_351_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6989);
    acc = helper_351_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6990);
    acc = helper_351_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6991);
    acc = helper_351_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6992);
    acc = helper_351_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6993);
    acc = helper_351_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6994);
    acc = helper_351_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6995);
    acc = helper_351_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6996);
    acc = helper_351_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6997);
    acc = helper_351_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6998);
    acc = helper_351_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6999);
    acc = helper_351_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7000);
    acc = helper_351_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7001);
    acc = helper_351_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7002);
    acc
}

pub fn helper_351_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(351);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10881)
}

pub fn helper_351_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(352);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10882)
}

pub fn helper_351_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(353);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10883)
}

pub fn helper_351_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(354);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10884)
}

pub fn helper_351_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(355);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10885)
}

pub fn helper_351_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(356);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10886)
}

pub fn helper_351_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(357);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10887)
}

pub fn helper_351_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(358);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10888)
}

pub fn helper_351_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(359);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10889)
}

pub fn helper_351_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(360);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10890)
}

pub fn helper_351_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(361);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10891)
}

pub fn helper_351_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(362);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10892)
}

pub fn helper_351_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(363);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10893)
}

pub fn helper_351_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(364);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10894)
}

pub fn helper_351_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(365);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10895)
}

pub fn helper_351_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(366);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10896)
}

pub fn helper_351_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(367);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10897)
}

pub fn helper_351_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(368);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10898)
}

pub fn helper_351_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(369);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10899)
}

pub fn helper_351_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(370);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10900)
}

pub fn helper_351_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(371);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10901)
}

pub fn helper_351_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(372);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10902)
}

pub fn helper_351_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(373);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10903)
}

pub fn helper_351_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(374);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10904)
}

pub fn helper_351_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(375);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10905)
}

pub fn helper_351_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(376);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10906)
}

pub fn helper_351_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(377);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10907)
}

pub fn helper_351_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(378);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10908)
}

pub fn helper_351_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(379);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10909)
}

pub fn helper_351_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(380);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10910)
}

pub fn helper_351_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(381);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10911)
}

pub fn helper_351_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(382);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10912)
}

pub fn helper_351_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(383);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10913)
}

pub fn helper_351_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(384);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10914)
}

pub fn helper_351_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(385);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10915)
}

pub fn helper_351_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(386);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10916)
}
