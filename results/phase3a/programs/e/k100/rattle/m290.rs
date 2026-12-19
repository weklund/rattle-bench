pub fn mix_290(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(307);
    acc = helper_290_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5930);
    acc = helper_290_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5931);
    acc = helper_290_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5932);
    acc = helper_290_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5933);
    acc = helper_290_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5934);
    acc = helper_290_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5935);
    acc = helper_290_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5936);
    acc = helper_290_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5937);
    acc = helper_290_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5938);
    acc = helper_290_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5939);
    acc = helper_290_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5940);
    acc = helper_290_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5941);
    acc = helper_290_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5942);
    acc = helper_290_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5943);
    acc = helper_290_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5944);
    acc = helper_290_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5945);
    acc = helper_290_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5946);
    acc = helper_290_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5947);
    acc = helper_290_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5948);
    acc = helper_290_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5949);
    acc = helper_290_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5950);
    acc = helper_290_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5951);
    acc = helper_290_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5952);
    acc = helper_290_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5953);
    acc = helper_290_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5954);
    acc = helper_290_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5955);
    acc = helper_290_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5956);
    acc = helper_290_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5957);
    acc = helper_290_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5958);
    acc = helper_290_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5959);
    acc = helper_290_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5960);
    acc = helper_290_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5961);
    acc = helper_290_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5962);
    acc = helper_290_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5963);
    acc = helper_290_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5964);
    acc = helper_290_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5965);
    acc
}

pub fn helper_290_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(290);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8990)
}

pub fn helper_290_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(291);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8991)
}

pub fn helper_290_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(292);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8992)
}

pub fn helper_290_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(293);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8993)
}

pub fn helper_290_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(294);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8994)
}

pub fn helper_290_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(295);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8995)
}

pub fn helper_290_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(296);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8996)
}

pub fn helper_290_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(297);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8997)
}

pub fn helper_290_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(298);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8998)
}

pub fn helper_290_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(299);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8999)
}

pub fn helper_290_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(300);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9000)
}

pub fn helper_290_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(301);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9001)
}

pub fn helper_290_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(302);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9002)
}

pub fn helper_290_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(303);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9003)
}

pub fn helper_290_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(304);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9004)
}

pub fn helper_290_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(305);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9005)
}

pub fn helper_290_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(306);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9006)
}

pub fn helper_290_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(307);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9007)
}

pub fn helper_290_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(308);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9008)
}

pub fn helper_290_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(309);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9009)
}

pub fn helper_290_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(310);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9010)
}

pub fn helper_290_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(311);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9011)
}

pub fn helper_290_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(312);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9012)
}

pub fn helper_290_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(313);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9013)
}

pub fn helper_290_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(314);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9014)
}

pub fn helper_290_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(315);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9015)
}

pub fn helper_290_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(316);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9016)
}

pub fn helper_290_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(317);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9017)
}

pub fn helper_290_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(318);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9018)
}

pub fn helper_290_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(319);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9019)
}

pub fn helper_290_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(320);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9020)
}

pub fn helper_290_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(321);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9021)
}

pub fn helper_290_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(322);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9022)
}

pub fn helper_290_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(323);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9023)
}

pub fn helper_290_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(324);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9024)
}

pub fn helper_290_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(325);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9025)
}
