pub fn mix_286(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(303);
    acc = helper_286_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5862);
    acc = helper_286_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5863);
    acc = helper_286_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5864);
    acc = helper_286_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5865);
    acc = helper_286_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5866);
    acc = helper_286_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5867);
    acc = helper_286_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5868);
    acc = helper_286_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5869);
    acc = helper_286_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5870);
    acc = helper_286_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5871);
    acc = helper_286_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5872);
    acc = helper_286_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5873);
    acc = helper_286_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5874);
    acc = helper_286_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5875);
    acc = helper_286_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5876);
    acc = helper_286_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5877);
    acc = helper_286_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5878);
    acc = helper_286_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5879);
    acc = helper_286_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5880);
    acc = helper_286_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5881);
    acc = helper_286_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5882);
    acc = helper_286_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5883);
    acc = helper_286_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5884);
    acc = helper_286_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5885);
    acc = helper_286_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5886);
    acc = helper_286_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5887);
    acc = helper_286_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5888);
    acc = helper_286_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5889);
    acc = helper_286_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5890);
    acc = helper_286_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5891);
    acc = helper_286_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5892);
    acc = helper_286_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5893);
    acc = helper_286_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5894);
    acc = helper_286_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5895);
    acc = helper_286_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5896);
    acc = helper_286_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5897);
    acc
}

pub fn helper_286_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(286);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8866)
}

pub fn helper_286_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(287);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8867)
}

pub fn helper_286_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(288);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8868)
}

pub fn helper_286_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(289);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8869)
}

pub fn helper_286_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(290);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8870)
}

pub fn helper_286_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(291);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8871)
}

pub fn helper_286_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(292);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8872)
}

pub fn helper_286_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(293);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8873)
}

pub fn helper_286_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(294);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8874)
}

pub fn helper_286_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(295);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8875)
}

pub fn helper_286_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(296);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8876)
}

pub fn helper_286_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(297);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8877)
}

pub fn helper_286_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(298);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8878)
}

pub fn helper_286_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(299);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8879)
}

pub fn helper_286_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(300);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8880)
}

pub fn helper_286_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(301);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8881)
}

pub fn helper_286_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(302);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8882)
}

pub fn helper_286_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(303);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8883)
}

pub fn helper_286_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(304);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8884)
}

pub fn helper_286_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(305);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8885)
}

pub fn helper_286_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(306);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8886)
}

pub fn helper_286_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(307);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8887)
}

pub fn helper_286_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(308);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8888)
}

pub fn helper_286_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(309);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8889)
}

pub fn helper_286_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(310);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8890)
}

pub fn helper_286_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(311);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8891)
}

pub fn helper_286_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(312);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8892)
}

pub fn helper_286_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(313);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8893)
}

pub fn helper_286_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(314);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8894)
}

pub fn helper_286_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(315);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8895)
}

pub fn helper_286_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(316);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8896)
}

pub fn helper_286_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(317);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8897)
}

pub fn helper_286_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(318);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8898)
}

pub fn helper_286_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(319);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8899)
}

pub fn helper_286_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(320);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8900)
}

pub fn helper_286_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(321);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8901)
}
