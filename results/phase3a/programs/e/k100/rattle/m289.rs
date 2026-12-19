pub fn mix_289(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(306);
    acc = helper_289_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5913);
    acc = helper_289_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5914);
    acc = helper_289_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5915);
    acc = helper_289_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5916);
    acc = helper_289_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5917);
    acc = helper_289_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5918);
    acc = helper_289_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5919);
    acc = helper_289_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5920);
    acc = helper_289_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5921);
    acc = helper_289_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5922);
    acc = helper_289_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5923);
    acc = helper_289_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5924);
    acc = helper_289_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5925);
    acc = helper_289_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5926);
    acc = helper_289_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5927);
    acc = helper_289_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5928);
    acc = helper_289_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5929);
    acc = helper_289_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5930);
    acc = helper_289_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5931);
    acc = helper_289_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5932);
    acc = helper_289_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5933);
    acc = helper_289_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5934);
    acc = helper_289_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5935);
    acc = helper_289_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5936);
    acc = helper_289_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5937);
    acc = helper_289_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5938);
    acc = helper_289_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5939);
    acc = helper_289_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5940);
    acc = helper_289_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5941);
    acc = helper_289_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5942);
    acc = helper_289_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5943);
    acc = helper_289_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5944);
    acc = helper_289_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5945);
    acc = helper_289_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5946);
    acc = helper_289_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5947);
    acc = helper_289_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5948);
    acc
}

pub fn helper_289_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(289);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8959)
}

pub fn helper_289_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(290);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8960)
}

pub fn helper_289_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(291);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8961)
}

pub fn helper_289_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(292);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8962)
}

pub fn helper_289_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(293);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8963)
}

pub fn helper_289_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(294);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8964)
}

pub fn helper_289_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(295);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8965)
}

pub fn helper_289_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(296);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8966)
}

pub fn helper_289_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(297);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8967)
}

pub fn helper_289_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(298);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8968)
}

pub fn helper_289_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(299);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8969)
}

pub fn helper_289_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(300);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8970)
}

pub fn helper_289_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(301);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8971)
}

pub fn helper_289_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(302);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8972)
}

pub fn helper_289_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(303);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8973)
}

pub fn helper_289_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(304);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8974)
}

pub fn helper_289_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(305);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8975)
}

pub fn helper_289_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(306);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8976)
}

pub fn helper_289_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(307);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8977)
}

pub fn helper_289_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(308);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8978)
}

pub fn helper_289_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(309);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8979)
}

pub fn helper_289_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(310);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8980)
}

pub fn helper_289_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(311);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8981)
}

pub fn helper_289_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(312);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8982)
}

pub fn helper_289_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(313);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8983)
}

pub fn helper_289_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(314);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8984)
}

pub fn helper_289_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(315);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8985)
}

pub fn helper_289_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(316);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8986)
}

pub fn helper_289_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(317);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8987)
}

pub fn helper_289_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(318);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8988)
}

pub fn helper_289_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(319);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8989)
}

pub fn helper_289_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(320);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8990)
}

pub fn helper_289_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(321);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8991)
}

pub fn helper_289_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(322);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8992)
}

pub fn helper_289_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(323);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8993)
}

pub fn helper_289_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(324);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8994)
}
