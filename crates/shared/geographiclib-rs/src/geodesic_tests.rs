//! geodesic.rs's tests (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use super::*;
use crate::geodesic_line::GeodesicLine;
use approx::assert_relative_eq;
use std::io::BufRead;

#[allow(clippy::type_complexity)]
const TESTCASES: &[(f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64)] = &[
    (
        35.60777,
        -139.44815,
        111.098748429560326,
        -11.17491,
        -69.95921,
        129.289270889708762,
        8935244.5604818305,
        80.50729714281974,
        6273170.2055303837,
        0.16606318447386067,
        0.16479116945612937,
        12841384694976.432,
    ),
    (
        55.52454,
        106.05087,
        22.020059880982801,
        77.03196,
        197.18234,
        109.112041110671519,
        4105086.1713924406,
        36.892740690445894,
        3828869.3344387607,
        0.80076349608092607,
        0.80101006984201008,
        61674961290615.615,
    ),
    (
        -21.97856,
        142.59065,
        -32.44456876433189,
        41.84138,
        98.56635,
        -41.84359951440466,
        8394328.894657671,
        75.62930491011522,
        6161154.5773110616,
        0.24816339233950381,
        0.24930251203627892,
        -6637997720646.717,
    ),
    (
        -66.99028,
        112.2363,
        173.73491240878403,
        -12.70631,
        285.90344,
        2.512956620913668,
        11150344.2312080241,
        100.278634181155759,
        6289939.5670446687,
        -0.17199490274700385,
        -0.17722569526345708,
        -121287239862139.744,
    ),
    (
        -17.42761,
        173.34268,
        -159.033557661192928,
        -15.84784,
        5.93557,
        -20.787484651536988,
        16076603.1631180673,
        144.640108810286253,
        3732902.1583877189,
        -0.81273638700070476,
        -0.81299800519154474,
        97825992354058.708,
    ),
    (
        32.84994,
        48.28919,
        150.492927788121982,
        -56.28556,
        202.29132,
        48.113449399816759,
        16727068.9438164461,
        150.565799985466607,
        3147838.1910180939,
        -0.87334918086923126,
        -0.86505036767110637,
        -72445258525585.010,
    ),
    (
        6.96833,
        52.74123,
        92.581585386317712,
        -7.39675,
        206.17291,
        90.721692165923907,
        17102477.2496958388,
        154.147366239113561,
        2772035.6169917581,
        -0.89991282520302447,
        -0.89986892177110739,
        -1311796973197.995,
    ),
    (
        -50.56724,
        -16.30485,
        -105.439679907590164,
        -33.56571,
        -94.97412,
        -47.348547835650331,
        6455670.5118668696,
        58.083719495371259,
        5409150.7979815838,
        0.53053508035997263,
        0.52988722644436602,
        41071447902810.047,
    ),
    (
        -58.93002,
        -8.90775,
        140.965397902500679,
        -8.91104,
        133.13503,
        19.255429433416599,
        11756066.0219864627,
        105.755691241406877,
        6151101.2270708536,
        -0.26548622269867183,
        -0.27068483874510741,
        -86143460552774.735,
    ),
    (
        -68.82867,
        -74.28391,
        93.774347763114881,
        -50.63005,
        -8.36685,
        34.65564085411343,
        3956936.926063544,
        35.572254987389284,
        3708890.9544062657,
        0.81443963736383502,
        0.81420859815358342,
        -41845309450093.787,
    ),
    (
        -10.62672,
        -32.0898,
        -86.426713286747751,
        5.883,
        -134.31681,
        -80.473780971034875,
        11470869.3864563009,
        103.387395634504061,
        6184411.6622659713,
        -0.23138683500430237,
        -0.23155097622286792,
        4198803992123.548,
    ),
    (
        -21.76221,
        166.90563,
        29.319421206936428,
        48.72884,
        213.97627,
        43.508671946410168,
        9098627.3986554915,
        81.963476716121964,
        6299240.9166992283,
        0.13965943368590333,
        0.14152969707656796,
        10024709850277.476,
    ),
    (
        -19.79938,
        -174.47484,
        71.167275780171533,
        -11.99349,
        -154.35109,
        65.589099775199228,
        2319004.8601169389,
        20.896611684802389,
        2267960.8703918325,
        0.93427001867125849,
        0.93424887135032789,
        -3935477535005.785,
    ),
    (
        -11.95887,
        -116.94513,
        92.712619830452549,
        4.57352,
        7.16501,
        78.64960934409585,
        13834722.5801401374,
        124.688684161089762,
        5228093.177931598,
        -0.56879356755666463,
        -0.56918731952397221,
        -9919582785894.853,
    ),
    (
        -87.85331,
        85.66836,
        -65.120313040242748,
        66.48646,
        16.09921,
        -4.888658719272296,
        17286615.3147144645,
        155.58592449699137,
        2635887.4729110181,
        -0.90697975771398578,
        -0.91095608883042767,
        42667211366919.534,
    ),
    (
        1.74708,
        128.32011,
        -101.584843631173858,
        -11.16617,
        11.87109,
        -86.325793296437476,
        12942901.1241347408,
        116.650512484301857,
        5682744.8413270572,
        -0.44857868222697644,
        -0.44824490340007729,
        10763055294345.653,
    ),
    (
        -25.72959,
        -144.90758,
        -153.647468693117198,
        -57.70581,
        -269.17879,
        -48.343983158876487,
        9413446.7452453107,
        84.664533838404295,
        6356176.6898881281,
        0.09492245755254703,
        0.09737058264766572,
        74515122850712.444,
    ),
    (
        -41.22777,
        122.32875,
        14.285113402275739,
        -7.57291,
        130.37946,
        10.805303085187369,
        3812686.035106021,
        34.34330804743883,
        3588703.8812128856,
        0.82605222593217889,
        0.82572158200920196,
        -2456961531057.857,
    ),
    (
        11.01307,
        138.25278,
        79.43682622782374,
        6.62726,
        247.05981,
        103.708090215522657,
        11911190.819018408,
        107.341669954114577,
        6070904.722786735,
        -0.29767608923657404,
        -0.29785143390252321,
        17121631423099.696,
    ),
    (
        -29.47124,
        95.14681,
        -163.779130441688382,
        -27.46601,
        -69.15955,
        -15.909335945554969,
        13487015.8381145492,
        121.294026715742277,
        5481428.9945736388,
        -0.51527225545373252,
        -0.51556587964721788,
        104679964020340.318,
    ),
];

#[test]
fn test_inverse_and_direct() -> Result<(), String> {
    // See python/test_geodesic.py
    let geod = Geodesic::wgs84();
    let (_a12, s12, _azi1, _azi2, _m12, _M12, _M21, _S12) =
        geod._gen_inverse_azi(0.0, 0.0, 1.0, 1.0, caps::STANDARD);
    assert_eq!(s12, 156899.56829134026);

    // Test inverse
    for (lat1, lon1, azi1, lat2, lon2, azi2, s12, a12, m12, M12, M21, S12) in TESTCASES.iter() {
        let (
            computed_a12,
            computed_s12,
            computed_azi1,
            computed_azi2,
            computed_m12,
            computed_M12,
            computed_M21,
            computed_S12,
        ) = geod._gen_inverse_azi(*lat1, *lon1, *lat2, *lon2, caps::ALL | caps::LONG_UNROLL);
        assert_relative_eq!(computed_azi1, azi1, epsilon = 1e-13f64);
        assert_relative_eq!(computed_azi2, azi2, epsilon = 1e-13f64);
        assert_relative_eq!(computed_s12, s12, epsilon = 1e-8f64);
        assert_relative_eq!(computed_a12, a12, epsilon = 1e-13f64);
        assert_relative_eq!(computed_m12, m12, epsilon = 1e-8f64);
        assert_relative_eq!(computed_M12, M12, epsilon = 1e-15f64);
        assert_relative_eq!(computed_M21, M21, epsilon = 1e-15f64);
        assert_relative_eq!(computed_S12, S12, epsilon = 0.1f64);
    }

    // Test direct
    for (lat1, lon1, azi1, lat2, lon2, azi2, s12, a12, m12, M12, M21, S12) in TESTCASES.iter() {
        let (
            computed_a12,
            computed_lat2,
            computed_lon2,
            computed_azi2,
            _computed_s12,
            computed_m12,
            computed_M12,
            computed_M21,
            computed_S12,
        ) = geod._gen_direct(
            *lat1,
            *lon1,
            *azi1,
            false,
            *s12,
            caps::ALL | caps::LONG_UNROLL,
        );
        assert_relative_eq!(computed_lat2, lat2, epsilon = 1e-13f64);
        assert_relative_eq!(computed_lon2, lon2, epsilon = 1e-13f64);
        assert_relative_eq!(computed_azi2, azi2, epsilon = 1e-13f64);
        assert_relative_eq!(computed_a12, a12, epsilon = 1e-13f64);
        assert_relative_eq!(computed_m12, m12, epsilon = 1e-8f64);
        assert_relative_eq!(computed_M12, M12, epsilon = 1e-15f64);
        assert_relative_eq!(computed_M21, M21, epsilon = 1e-15f64);
        assert_relative_eq!(computed_S12, S12, epsilon = 0.1f64);
    }
    Ok(())
}

#[test]
fn test_arcdirect() {
    // Corresponds with ArcDirectCheck from Java, or test_arcdirect from Python
    let geod = Geodesic::wgs84();
    for (lat1, lon1, azi1, lat2, lon2, azi2, s12, a12, m12, M12, M21, S12) in TESTCASES.iter() {
        let (
            _computed_a12,
            computed_lat2,
            computed_lon2,
            computed_azi2,
            computed_s12,
            computed_m12,
            computed_M12,
            computed_M21,
            computed_S12,
        ) = geod._gen_direct(
            *lat1,
            *lon1,
            *azi1,
            true,
            *a12,
            caps::ALL | caps::LONG_UNROLL,
        );
        assert_relative_eq!(computed_lat2, lat2, epsilon = 1e-13);
        assert_relative_eq!(computed_lon2, lon2, epsilon = 1e-13);
        assert_relative_eq!(computed_azi2, azi2, epsilon = 1e-13);
        assert_relative_eq!(computed_s12, s12, epsilon = 1e-8);
        assert_relative_eq!(computed_m12, m12, epsilon = 1e-8);
        assert_relative_eq!(computed_M12, M12, epsilon = 1e-15);
        assert_relative_eq!(computed_M21, M21, epsilon = 1e-15);
        assert_relative_eq!(computed_S12, S12, epsilon = 0.1);
    }
}

#[test]
fn test_geninverse() {
    let geod = Geodesic::wgs84();
    let res = geod._gen_inverse(0.0, 0.0, 1.0, 1.0, caps::STANDARD);
    assert_eq!(res.0, 1.4141938478710363);
    assert_eq!(res.1, 156899.56829134026);
    assert_eq!(res.2, 0.7094236375834774);
    assert_eq!(res.3, 0.7047823085448635);
    assert_eq!(res.4, 0.7095309793242709);
    assert_eq!(res.5, 0.7046742434480923);
    assert!(res.6.is_nan());
    assert!(res.7.is_nan());
    assert!(res.8.is_nan());
    assert!(res.9.is_nan());
}

#[test]
fn test_inverse_start() {
    let geod = Geodesic::wgs84();
    let res = geod._InverseStart(
        -0.017393909556108908,
        0.9998487145115275,
        1.0000010195104125,
        -0.0,
        1.0,
        1.0,
        0.017453292519943295,
        0.01745240643728351,
        0.9998476951563913,
        &mut [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
        &mut [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
    );
    assert_eq!(res.0, -1.0);
    assert_relative_eq!(res.1, 0.7095310092765433, epsilon = 1e-13);
    assert_relative_eq!(res.2, 0.7046742132893822, epsilon = 1e-13);
    assert!(res.3.is_nan());
    assert!(res.4.is_nan());
    assert_eq!(res.5, 1.0000002548969817);

    let res = geod._InverseStart(
        -0.017393909556108908,
        0.9998487145115275,
        1.0000010195104125,
        -0.0,
        1.0,
        1.0,
        0.017453292519943295,
        0.01745240643728351,
        0.9998476951563913,
        &mut [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
        &mut [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
    );
    assert_eq!(res.0, -1.0);
    assert_relative_eq!(res.1, 0.7095310092765433, epsilon = 1e-13);
    assert_relative_eq!(res.2, 0.7046742132893822, epsilon = 1e-13);
    assert!(res.3.is_nan());
    assert!(res.4.is_nan());
    assert_eq!(res.5, 1.0000002548969817);
}

#[test]
fn test_lambda12() {
    let geod = Geodesic::wgs84();
    let res1 = geod._Lambda12(
        -0.017393909556108908,
        0.9998487145115275,
        1.0000010195104125,
        -0.0,
        1.0,
        1.0,
        0.7095310092765433,
        0.7046742132893822,
        0.01745240643728351,
        0.9998476951563913,
        true,
        &mut [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
        &mut [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
        &mut [0.0, 1.0, 2.0, 3.0, 4.0, 5.0],
    );
    assert_eq!(res1.0, 1.4834408705897495e-09);
    assert_eq!(res1.1, 0.7094236675312185);
    assert_eq!(res1.2, 0.7047822783999007);
    assert_eq!(res1.3, 0.024682339962725352);
    assert_eq!(res1.4, -0.024679833885152578);
    assert_eq!(res1.5, 0.9996954065111039);
    assert_eq!(res1.6, -0.0);
    assert_eq!(res1.7, 1.0);
    assert_relative_eq!(res1.8, 0.0008355095326524276, epsilon = 1e-13);
    assert_eq!(res1.9, -5.8708496511415445e-05);
    assert_eq!(res1.10, 0.034900275148485);

    let res2 = geod._Lambda12(
        -0.017393909556108908,
        0.9998487145115275,
        1.0000010195104125,
        -0.0,
        1.0,
        1.0,
        0.7095309793242709,
        0.7046742434480923,
        0.01745240643728351,
        0.9998476951563913,
        true,
        &mut [
            0.0,
            -0.00041775465696698233,
            -4.362974596862037e-08,
            -1.2151022357848552e-11,
            -4.7588881620421004e-15,
            -2.226614930167366e-18,
            -1.1627237498131586e-21,
        ],
        &mut [
            0.0,
            -0.0008355098973052918,
            -1.7444619952659748e-07,
            -7.286557795511902e-11,
            -3.80472772706481e-14,
            -2.2251271876594078e-17,
            1.2789961247944744e-20,
        ],
        &mut [
            0.0,
            0.00020861391868413911,
            4.3547247296823945e-08,
            1.515432276542012e-11,
            6.645637323698485e-15,
            3.3399223952510497e-18,
        ],
    );
    assert_eq!(res2.0, 6.046459990680098e-17);
    assert_eq!(res2.1, 0.7094236375834774);
    assert_eq!(res2.2, 0.7047823085448635);
    assert_eq!(res2.3, 0.024682338906797385);
    assert_eq!(res2.4, -0.02467983282954624);
    assert_eq!(res2.5, 0.9996954065371639);
    assert_eq!(res2.6, -0.0);
    assert_eq!(res2.7, 1.0);
    assert_relative_eq!(res2.8, 0.0008355096040059597, epsilon = 1e-18);
    assert_eq!(res2.9, -5.870849152149326e-05);
    assert_eq!(res2.10, 0.03490027216297455);
}

#[test]
fn test_lengths() {
    // Results taken from the python implementation
    let geod = Geodesic::wgs84();
    let mut c1a = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let mut c2a = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let res1 = geod._Lengths(
        0.0008355095326524276,
        0.024682339962725352,
        -0.024679833885152578,
        0.9996954065111039,
        1.0000010195104125,
        -0.0,
        1.0,
        1.0,
        0.9998487145115275,
        1.0,
        4101,
        &mut c1a,
        &mut c2a,
    );
    assert!(res1.0.is_nan());
    assert_eq!(res1.1, 0.024679842274314294);
    assert_eq!(res1.2, 0.0016717180169067588);
    assert!(res1.3.is_nan());
    assert!(res1.4.is_nan());

    let res2 = geod._Lengths(
        0.0008355096040059597,
        0.024682338906797385,
        -0.02467983282954624,
        0.9996954065371639,
        1.0000010195104125,
        -0.0,
        1.0,
        1.0,
        0.9998487145115275,
        1.0,
        4101,
        &mut [
            0.0,
            -0.00041775465696698233,
            -4.362974596862037e-08,
            -1.2151022357848552e-11,
            -4.7588881620421004e-15,
            -2.226614930167366e-18,
            -1.1627237498131586e-21,
        ],
        &mut [
            0.0,
            -0.0008355098973052918,
            -1.7444619952659748e-07,
            -7.286557795511902e-11,
            -3.80472772706481e-14,
            -2.2251271876594078e-17,
            1.2789961247944744e-20,
        ],
    );
    assert!(res2.0.is_nan());
    assert_eq!(res2.1, 0.02467984121870759);
    assert_eq!(res2.2, 0.0016717181597332804);
    assert!(res2.3.is_nan());
    assert!(res2.4.is_nan());

    let res3 = geod._Lengths(
        0.0008355096040059597,
        0.024682338906797385,
        -0.02467983282954624,
        0.9996954065371639,
        1.0000010195104125,
        -0.0,
        1.0,
        1.0,
        0.9998487145115275,
        1.0,
        1920,
        &mut [
            0.0,
            -0.00041775469264372037,
            -4.362975342068502e-08,
            -1.215102547098435e-11,
            -4.758889787701359e-15,
            -2.2266158809456692e-18,
            -1.1627243456014359e-21,
        ],
        &mut [
            0.0,
            -0.0008355099686589174,
            -1.744462293162189e-07,
            -7.286559662008413e-11,
            -3.804729026574989e-14,
            -2.2251281376754273e-17,
            1.2789967801615795e-20,
        ],
    );
    assert_eq!(res3.0, 0.024682347295447677);
    assert!(res3.1.is_nan());
    assert!(res3.2.is_nan());
    assert!(res3.3.is_nan());
    assert!(res3.4.is_nan());

    let res = geod._Lengths(
        0.0007122620325664751,
        1.405117407023628,
        -0.8928657853278468,
        0.45032287238256896,
        1.0011366173804046,
        0.2969032234925426,
        0.9549075745221299,
        1.0001257451360057,
        0.8139459053827204,
        0.9811634781422108,
        1920,
        &mut [
            0.0,
            -0.0003561309485314716,
            -3.170731714689771e-08,
            -7.527972480734327e-12,
            -2.5133854116682488e-15,
            -1.0025061462383107e-18,
            -4.462794158625518e-22,
        ],
        &mut [
            0.0,
            -0.0007122622584701569,
            -1.2678416507678478e-07,
            -4.514641118748122e-11,
            -2.0096353119518367e-14,
            -1.0019350865558619e-17,
            4.90907357448807e-21,
        ],
    );
    assert_eq!(res.0, 1.4056304412645388);
    assert!(res.1.is_nan());
    assert!(res.2.is_nan());
    assert!(res.3.is_nan());
    assert!(res.4.is_nan());
}

#[test]
fn test_goed__C4f() {
    let geod = Geodesic::wgs84();
    let mut c = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    geod._C4f(0.12, &mut c);
    assert_eq!(
        c,
        [
            0.6420952961066771,
            0.0023680700061156517,
            9.96704067834604e-05,
            5.778187189466089e-06,
            3.9979026199316593e-07,
            3.2140078103714466e-08,
        ]
    );
}

#[test]
fn test_goed__C3f() {
    let geod = Geodesic::wgs84();
    let mut c = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    geod._C3f(0.12, &mut c);
    assert_eq!(
        c,
        [
            1.0,
            0.031839442894193756,
            0.0009839921354137713,
            5.0055242248766214e-05,
            3.1656788204092044e-06,
            2.0412e-07,
        ]
    );
}

#[test]
fn test_goed__A3f() {
    let geod = Geodesic::wgs84();
    assert_eq!(geod._A3f(0.12), 0.9363788874000158);
}

#[test]
fn test_geod_init() {
    // Check that after the init the variables are correctly set.
    // Actual values are taken from the python implementation
    let geod = Geodesic::wgs84();
    assert_eq!(geod.a, 6378137.0, "geod.a wrong");
    assert_eq!(geod.f, 0.0033528106647474805, "geod.f wrong");
    assert_eq!(geod._f1, 0.9966471893352525, "geod._f1 wrong");
    assert_eq!(geod._e2, 0.0066943799901413165, "geod._e2 wrong");
    assert_eq!(geod._ep2, 0.006739496742276434, "geod._ep2 wrong");
    assert_eq!(geod._n, 0.0016792203863837047, "geod._n wrong");
    assert_eq!(geod._b, 6356752.314245179, "geod._b wrong");
    assert_eq!(geod._c2, 40589732499314.76, "geod._c2 wrong");
    assert_eq!(geod._etol2, 3.6424611488788524e-08, "geod._etol2 wrong");
    assert_eq!(
        geod._A3x,
        [
            -0.0234375,
            -0.046927475637074494,
            -0.06281503005876607,
            -0.2502088451303832,
            -0.49916038980680816,
            1.0
        ],
        "geod._A3x wrong"
    );

    assert_eq!(
        geod._C3x,
        [
            0.0234375,
            0.03908873781853724,
            0.04695366939653196,
            0.12499964752736174,
            0.24958019490340408,
            0.01953125,
            0.02345061890926862,
            0.046822392185686165,
            0.062342661206936094,
            0.013671875,
            0.023393770302437927,
            0.025963026642854565,
            0.013671875,
            0.01362595881755982,
            0.008203125
        ],
        "geod._C3x wrong"
    );
    assert_eq!(
        geod._C4x,
        [
            0.00646020646020646,
            0.0035037627212872787,
            0.034742279454780166,
            -0.01921732223244865,
            -0.19923321555984239,
            0.6662190894642603,
            0.000111000111000111,
            0.003426620602971002,
            -0.009510765372597735,
            -0.01893413691235592,
            0.0221370239510936,
            0.0007459207459207459,
            -0.004142006291321442,
            -0.00504225176309005,
            0.007584982177746079,
            -0.0021565735851450138,
            -0.001962613370670692,
            0.0036104265913438913,
            -0.0009472009472009472,
            0.0020416649913317735,
            0.0012916376552740189
        ],
        "geod._C4x wrong"
    );
}

// The test_std_geodesic_* tests below are based on Karney's GeodSolve unit
// tests, found in many geographiclib variants.
// The versions below are mostly adapted from their Java counterparts,
// which use a testing structure more similar to Rust than do the C++ versions.
// Note that the Java tests often incorporate more than one of the C++ tests,
// and take their name from the lowest-numbered test in the set.
// These tests use that convention as well.

#[test]
fn test_std_geodesic_geodsolve0() {
    let geod = Geodesic::wgs84();
    let (s12, azi1, azi2, _a12) = geod.inverse(40.6, -73.8, 49.01666667, 2.55);
    assert_relative_eq!(azi1, 53.47022, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 111.59367, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 5853226.0, epsilon = 0.5);
}

#[test]
fn test_std_geodesic_geodsolve1() {
    let geod = Geodesic::wgs84();
    let (lat2, lon2, azi2) = geod.direct(40.63972222, -73.77888889, 53.5, 5850e3);
    assert_relative_eq!(lat2, 49.01467, epsilon = 0.5e-5);
    assert_relative_eq!(lon2, 2.56106, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 111.62947, epsilon = 0.5e-5);
}

#[test]
fn test_std_geodesic_geodsolve2() {
    // Check fix for antipodal prolate bug found 2010-09-04
    let geod = Geodesic::new(6.4e6, -1f64 / 150.0);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.07476, 0.0, -0.07476, 180.0);
    assert_relative_eq!(azi1, 90.00078, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 90.00078, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 20106193.0, epsilon = 0.5);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.1, 0.0, -0.1, 180.0);
    assert_relative_eq!(azi1, 90.00105, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 90.00105, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 20106193.0, epsilon = 0.5);
}

#[test]
fn test_std_geodesic_geodsolve4() {
    // Check fix for short line bug found 2010-05-21
    let geod = Geodesic::wgs84();
    let s12: f64 = geod.inverse(36.493349428792, 0.0, 36.49334942879201, 0.0000008);
    assert_relative_eq!(s12, 0.072, epsilon = 0.5e-3);
}

#[test]
fn test_std_geodesic_geodsolve5() {
    // Check fix for point2=pole bug found 2010-05-03
    let geod = Geodesic::wgs84();
    let (lat2, lon2, azi2) = geod.direct(0.01777745589997, 30.0, 0.0, 10e6);
    assert_relative_eq!(lat2, 90.0, epsilon = 0.5e-5);
    if lon2 < 0.0 {
        assert_relative_eq!(lon2, -150.0, epsilon = 0.5e-5);
        assert_relative_eq!(azi2.abs(), 180.0, epsilon = 0.5e-5);
    } else {
        assert_relative_eq!(lon2, 30.0, epsilon = 0.5e-5);
        assert_relative_eq!(azi2, 0.0, epsilon = 0.5e-5);
    }
}

#[test]
fn test_std_geodesic_geodsolve6() {
    // Check fix for volatile sbet12a bug found 2011-06-25 (gcc 4.4.4
    // x86 -O3).  Found again on 2012-03-27 with tdm-mingw32 (g++ 4.6.1).
    let geod = Geodesic::wgs84();
    let s12: f64 = geod.inverse(
        88.202499451857,
        0.0,
        -88.202499451857,
        179.981022032992859592,
    );
    assert_relative_eq!(s12, 20003898.214, epsilon = 0.5e-3);
    let s12: f64 = geod.inverse(
        89.333123580033,
        0.0,
        -89.333123580032997687,
        179.99295812360148422,
    );
    assert_relative_eq!(s12, 20003926.881, epsilon = 0.5e-3);
}

#[test]
fn test_std_geodesic_geodsolve9() {
    // Check fix for volatile x bug found 2011-06-25 (gcc 4.4.4 x86 -O3)
    let geod = Geodesic::wgs84();
    let s12: f64 = geod.inverse(
        56.320923501171,
        0.0,
        -56.320923501171,
        179.664747671772880215,
    );
    assert_relative_eq!(s12, 19993558.287, epsilon = 0.5e-3);
}

#[test]
fn test_std_geodesic_geodsolve10() {
    // Check fix for adjust tol1_ bug found 2011-06-25 (Visual Studio
    // 10 rel + debug)
    let geod = Geodesic::wgs84();
    let s12: f64 = geod.inverse(
        52.784459512564,
        0.0,
        -52.784459512563990912,
        179.634407464943777557,
    );
    assert_relative_eq!(s12, 19991596.095, epsilon = 0.5e-3);
}

#[test]
fn test_std_geodesic_geodsolve11() {
    // Check fix for bet2 = -bet1 bug found 2011-06-25 (Visual Studio
    // 10 rel + debug)
    let geod = Geodesic::wgs84();
    let s12: f64 = geod.inverse(
        48.522876735459,
        0.0,
        -48.52287673545898293,
        179.599720456223079643,
    );
    assert_relative_eq!(s12, 19989144.774, epsilon = 0.5e-3);
}

#[test]
fn test_std_geodesic_geodsolve12() {
    // Check fix for inverse geodesics on extreme prolate/oblate
    // ellipsoids Reported 2012-08-29 Stefan Guenther
    // <stefan.gunther@embl.de>; fixed 2012-10-07
    let geod = Geodesic::new(89.8, -1.83);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, -10.0, 160.0);
    assert_relative_eq!(azi1, 120.27, epsilon = 1e-2);
    assert_relative_eq!(azi2, 105.15, epsilon = 1e-2);
    assert_relative_eq!(s12, 266.7, epsilon = 1e-1);
}

#[test]
fn test_std_geodesic_geodsolve14() {
    // Check fix for inverse ignoring lon12 = nan
    let geod = Geodesic::wgs84();
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 1.0, f64::NAN);
    assert!(azi1.is_nan());
    assert!(azi2.is_nan());
    assert!(s12.is_nan());
}

#[test]
fn test_std_geodesic_geodsolve15() {
    // Initial implementation of Math::eatanhe was wrong for e^2 < 0.  This
    // checks that this is fixed.
    let geod = Geodesic::new(6.4e6, -1f64 / 150.0);
    let (_lat2, _lon2, _azi2, _m12, _M12, _M21, S12, _a12) = geod.direct(1.0, 2.0, 3.0, 4.0);
    assert_relative_eq!(S12, 23700.0, epsilon = 0.5);
}

#[test]
fn test_std_geodesic_geodsolve17() {
    // Check fix for LONG_UNROLL bug found on 2015-05-07
    let geod = Geodesic::new(6.4e6, -1f64 / 150.0);
    let (_a12, lat2, lon2, azi2, _s12, _m12, _M12, _M21, _S12) = geod._gen_direct(
        40.0,
        -75.0,
        -10.0,
        false,
        2e7,
        caps::STANDARD | caps::LONG_UNROLL,
    );
    assert_relative_eq!(lat2, -39.0, epsilon = 1.0);
    assert_relative_eq!(lon2, -254.0, epsilon = 1.0);
    assert_relative_eq!(azi2, -170.0, epsilon = 1.0);

    let line = GeodesicLine::new(&geod, 40.0, -75.0, -10.0, None, None, None);
    let (_a12, lat2, lon2, azi2, _s12, _m12, _M12, _M21, _S12) =
        line._gen_position(false, 2e7, caps::STANDARD | caps::LONG_UNROLL);
    assert_relative_eq!(lat2, -39.0, epsilon = 1.0);
    assert_relative_eq!(lon2, -254.0, epsilon = 1.0);
    assert_relative_eq!(azi2, -170.0, epsilon = 1.0);

    let (lat2, lon2, azi2) = geod.direct(40.0, -75.0, -10.0, 2e7);
    assert_relative_eq!(lat2, -39.0, epsilon = 1.0);
    assert_relative_eq!(lon2, 105.0, epsilon = 1.0);
    assert_relative_eq!(azi2, -170.0, epsilon = 1.0);

    let (_a12, lat2, lon2, azi2, _s12, _m12, _M12, _M21, _S12) =
        line._gen_position(false, 2e7, caps::STANDARD);
    assert_relative_eq!(lat2, -39.0, epsilon = 1.0);
    assert_relative_eq!(lon2, 105.0, epsilon = 1.0);
    assert_relative_eq!(azi2, -170.0, epsilon = 1.0);
}

#[test]
fn test_std_geodesic_geodsolve26() {
    // Check 0/0 problem with area calculation on sphere 2015-09-08
    let geod = Geodesic::new(6.4e6, 0.0);
    let (_a12, _s12, _salp1, _calp1, _salp2, _calp2, _m12, _M12, _M21, S12) =
        geod._gen_inverse(1.0, 2.0, 3.0, 4.0, caps::AREA);
    assert_relative_eq!(S12, 49911046115.0, epsilon = 0.5);
}

#[test]
fn test_std_geodesic_geodsolve28() {
    // Check for bad placement of assignment of r.a12 with |f| > 0.01 (bug in
    // Java implementation fixed on 2015-05-19).
    let geod = Geodesic::new(6.4e6, 0.1);
    let (a12, _lat2, _lon2, _azi2, _s12, _m12, _M12, _M21, _S12) =
        geod._gen_direct(1.0, 2.0, 10.0, false, 5e6, caps::STANDARD);
    assert_relative_eq!(a12, 48.55570690, epsilon = 0.5e-8);
}

#[test]
fn test_std_geodesic_geodsolve29() {
    // Check longitude unrolling with inverse calculation 2015-09-16
    let geod = Geodesic::wgs84();
    let (_a12, s12, _salp1, _calp1, _salp2, _calp2, _m12, _M12, _M21, _S12) =
        geod._gen_inverse(0.0, 539.0, 0.0, 181.0, caps::STANDARD);
    // Note: This is also supposed to check adjusted longitudes, but geographiclib-rs
    //       doesn't seem to support that as of 2021/01/18.
    // assert_relative_eq!(lon1, 179, epsilon = 1e-10);
    // assert_relative_eq!(lon2, -179, epsilon = 1e-10);
    assert_relative_eq!(s12, 222639.0, epsilon = 0.5);
    let (_a12, s12, _salp1, _calp1, _salp2, _calp2, _m12, _M12, _M21, _S12) =
        geod._gen_inverse(0.0, 539.0, 0.0, 181.0, caps::STANDARD | caps::LONG_UNROLL);
    // assert_relative_eq!(lon1, 539, epsilon = 1e-10);
    // assert_relative_eq!(lon2, 541, epsilon = 1e-10);
    assert_relative_eq!(s12, 222639.0, epsilon = 0.5);
}

#[test]
fn test_std_geodesic_geodsolve33() {
    // Check max(-0.0,+0.0) issues 2015-08-22 (triggered by bugs in Octave --
    // sind(-0.0) = +0.0 -- and in some version of Visual Studio --
    // fmod(-0.0, 360.0) = +0.0.
    let geod = Geodesic::wgs84();
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 0.0, 179.0);
    assert_relative_eq!(azi1, 90.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 90.0, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 19926189.0, epsilon = 0.5);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 0.0, 179.5);
    assert_relative_eq!(azi1, 55.96650, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 124.03350, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 19980862.0, epsilon = 0.5);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 0.0, 180.0);
    assert_relative_eq!(azi1, 0.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2.abs(), 180.0, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 20003931.0, epsilon = 0.5);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 1.0, 180.0);
    assert_relative_eq!(azi1, 0.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2.abs(), 180.0, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 19893357.0, epsilon = 0.5);

    let geod = Geodesic::new(6.4e6, 0.0);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 0.0, 179.0);
    assert_relative_eq!(azi1, 90.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 90.0, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 19994492.0, epsilon = 0.5);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 0.0, 180.0);
    assert_relative_eq!(azi1, 0.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2.abs(), 180.0, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 20106193.0, epsilon = 0.5);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 1.0, 180.0);
    assert_relative_eq!(azi1, 0.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2.abs(), 180.0, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 19994492.0, epsilon = 0.5);

    let geod = Geodesic::new(6.4e6, -1.0 / 300.0);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 0.0, 179.0);
    assert_relative_eq!(azi1, 90.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 90.0, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 19994492.0, epsilon = 0.5);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 0.0, 180.0);
    assert_relative_eq!(azi1, 90.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 90.0, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 20106193.0, epsilon = 0.5);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 0.5, 180.0);
    assert_relative_eq!(azi1, 33.02493, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 146.97364, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 20082617.0, epsilon = 0.5);
    let (s12, azi1, azi2, _a12) = geod.inverse(0.0, 0.0, 1.0, 180.0);
    assert_relative_eq!(azi1, 0.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2.abs(), 180.0, epsilon = 0.5e-5);
    assert_relative_eq!(s12, 20027270.0, epsilon = 0.5);
}

#[test]
fn test_std_geodesic_geodsolve55() {
    // Check fix for nan + point on equator or pole not returning all nans in
    // Geodesic::Inverse, found 2015-09-23.
    let geod = Geodesic::wgs84();
    let (s12, azi1, azi2, _a12) = geod.inverse(f64::NAN, 0.0, 0.0, 90.0);
    assert!(azi1.is_nan());
    assert!(azi2.is_nan());
    assert!(s12.is_nan());
    let (s12, azi1, azi2, _a12) = geod.inverse(f64::NAN, 0.0, 90.0, 3.0);
    assert!(azi1.is_nan());
    assert!(azi2.is_nan());
    assert!(s12.is_nan());
}

#[test]
fn test_std_geodesic_geodsolve59() {
    // Check for points close with longitudes close to 180 deg apart.
    let geod = Geodesic::wgs84();
    let (s12, azi1, azi2, _a12) = geod.inverse(5.0, 0.00000000000001, 10.0, 180.0);
    assert_relative_eq!(azi1, 0.000000000000035, epsilon = 1.5e-14);
    assert_relative_eq!(azi2, 179.99999999999996, epsilon = 1.5e-14);
    assert_relative_eq!(s12, 18345191.174332713, epsilon = 5e-9);
}

#[test]
fn test_std_geodesic_geodsolve61() {
    // Make sure small negative azimuths are west-going
    let geod = Geodesic::wgs84();
    let (_a12, lat2, lon2, azi2, _s12, _m12, _M12, _M21, _S12) = geod._gen_direct(
        45.0,
        0.0,
        -0.000000000000000003,
        false,
        1e7,
        caps::STANDARD | caps::LONG_UNROLL,
    );
    assert_relative_eq!(lat2, 45.30632, epsilon = 0.5e-5);
    assert_relative_eq!(lon2, -180.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2.abs(), 180.0, epsilon = 0.5e-5);
    // geographiclib-rs does not appear to support Geodesic.inverse_line or
    // or GeodesicLine.position as of 2021/01/18.
    // let line = geod.inverse_line(45, 0, 80, -0.000000000000000003);
    // let res = line.position(1e7, caps::STANDARD | caps::LONG_UNROLL);
    // assert_relative_eq!(lat2, 45.30632, epsilon = 0.5e-5);
    // assert_relative_eq!(lon2, -180, epsilon = 0.5e-5);
    // assert_relative_eq!(azi2.abs(), 180, epsilon = 0.5e-5);
}

// #[test]
// fn test_std_geodesic_geodsolve65() {
//     // Check for bug in east-going check in GeodesicLine (needed to check for
//     // sign of 0) and sign error in area calculation due to a bogus override
//     // of the code for alp12.  Found/fixed on 2015-12-19.
//     // These tests rely on Geodesic.inverse_line, which is not supported by
//     // geographiclib-rs as of 2021/01/18.
// }

// #[test]
// fn test_std_geodesic_geodsolve69() {
//     // Check for InverseLine if line is slightly west of S and that s13 is
//     // correctly set.
//     // These tests rely on Geodesic.inverse_line, which is not supported by
//     // geographiclib-rs as of 2021/01/18.
// }

// #[test]
// fn test_std_geodesic_geodsolve71() {
//     // Check that DirectLine sets s13.
//     // These tests rely on Geodesic.direct_line, which is not supported by
//     // geographiclib-rs as of 2021/01/18.
// }

#[test]
fn test_std_geodesic_geodsolve73() {
    // Check for backwards from the pole bug reported by Anon on 2016-02-13.
    // This only affected the Java implementation.  It was introduced in Java
    // version 1.44 and fixed in 1.46-SNAPSHOT on 2016-01-17.
    // Also the + sign on azi2 is a check on the normalizing of azimuths
    // (converting -0.0 to +0.0).
    let geod = Geodesic::wgs84();
    let (lat2, lon2, azi2) = geod.direct(90.0, 10.0, 180.0, -1e6);
    assert_relative_eq!(lat2, 81.04623, epsilon = 0.5e-5);
    assert_relative_eq!(lon2, -170.0, epsilon = 0.5e-5);
    assert_relative_eq!(azi2, 0.0, epsilon = 0.5e-5);
    assert!(azi2.is_sign_positive());
}

#[test]
fn test_std_geodesic_geodsolve74() {
    // Check fix for inaccurate areas, bug introduced in v1.46, fixed
    // 2015-10-16.
    let geod = Geodesic::wgs84();
    let (a12, s12, azi1, azi2, m12, M12, M21, S12) =
        geod._gen_inverse_azi(54.1589, 15.3872, 54.1591, 15.3877, caps::ALL);
    assert_relative_eq!(azi1, 55.723110355, epsilon = 5e-9);
    assert_relative_eq!(azi2, 55.723515675, epsilon = 5e-9);
    assert_relative_eq!(s12, 39.527686385, epsilon = 5e-9);
    assert_relative_eq!(a12, 0.000355495, epsilon = 5e-9);
    assert_relative_eq!(m12, 39.527686385, epsilon = 5e-9);
    assert_relative_eq!(M12, 0.999999995, epsilon = 5e-9);
    assert_relative_eq!(M21, 0.999999995, epsilon = 5e-9);
    assert_relative_eq!(S12, 286698586.30197, epsilon = 5e-4);
}

#[test]
fn test_std_geodesic_geodsolve76() {
    // The distance from Wellington and Salamanca (a classic failure of
    // Vincenty)
    let geod = Geodesic::wgs84();
    let (s12, azi1, azi2, _a12) = geod.inverse(
        -(41.0 + 19.0 / 60.0),
        174.0 + 49.0 / 60.0,
        40.0 + 58.0 / 60.0,
        -(5.0 + 30.0 / 60.0),
    );
    assert_relative_eq!(azi1, 160.39137649664, epsilon = 0.5e-11);
    assert_relative_eq!(azi2, 19.50042925176, epsilon = 0.5e-11);
    assert_relative_eq!(s12, 19960543.857179, epsilon = 0.5e-6);
}

#[test]
fn test_std_geodesic_geodsolve78() {
    // An example where the NGS calculator fails to converge
    let geod = Geodesic::wgs84();
    let (s12, azi1, azi2, _a12) = geod.inverse(27.2, 0.0, -27.1, 179.5);
    assert_relative_eq!(azi1, 45.82468716758, epsilon = 0.5e-11);
    assert_relative_eq!(azi2, 134.22776532670, epsilon = 0.5e-11);
    assert_relative_eq!(s12, 19974354.765767, epsilon = 0.5e-6);
}

#[test]
fn test_std_geodesic_geodsolve80() {
    // Some tests to add code coverage: computing scale in special cases + zero
    // length geodesic (includes GeodSolve80 - GeodSolve83).
    let geod = Geodesic::wgs84();
    let (_a12, _s12, _salp1, _calp1, _salp2, _calp2, _m12, M12, M21, _S12) =
        geod._gen_inverse(0.0, 0.0, 0.0, 90.0, caps::GEODESICSCALE);
    assert_relative_eq!(M12, -0.00528427534, epsilon = 0.5e-10);
    assert_relative_eq!(M21, -0.00528427534, epsilon = 0.5e-10);

    let (_a12, _s12, _salp1, _calp1, _salp2, _calp2, _m12, M12, M21, _S12) =
        geod._gen_inverse(0.0, 0.0, 1e-6, 1e-6, caps::GEODESICSCALE);
    assert_relative_eq!(M12, 1.0, epsilon = 0.5e-10);
    assert_relative_eq!(M21, 1.0, epsilon = 0.5e-10);

    let (a12, s12, azi1, azi2, m12, M12, M21, S12) =
        geod._gen_inverse_azi(20.001, 0.0, 20.001, 0.0, caps::ALL);
    assert_relative_eq!(a12, 0.0, epsilon = 1e-13);
    assert_relative_eq!(s12, 0.0, epsilon = 1e-8);
    assert_relative_eq!(azi1, 180.0, epsilon = 1e-13);
    assert_relative_eq!(azi2, 180.0, epsilon = 1e-13);
    assert_relative_eq!(m12, 0.0, epsilon = 1e-8);
    assert_relative_eq!(M12, 1.0, epsilon = 1e-15);
    assert_relative_eq!(M21, 1.0, epsilon = 1e-15);
    assert_relative_eq!(S12, 0.0, epsilon = 1e-10);

    let (a12, s12, azi1, azi2, m12, M12, M21, S12) =
        geod._gen_inverse_azi(90.0, 0.0, 90.0, 180.0, caps::ALL);
    assert_relative_eq!(a12, 0.0, epsilon = 1e-13);
    assert_relative_eq!(s12, 0.0, epsilon = 1e-8);
    assert_relative_eq!(azi1, 0.0, epsilon = 1e-13);
    assert_relative_eq!(azi2, 180.0, epsilon = 1e-13);
    assert_relative_eq!(m12, 0.0, epsilon = 1e-8);
    assert_relative_eq!(M12, 1.0, epsilon = 1e-15);
    assert_relative_eq!(M21, 1.0, epsilon = 1e-15);
    assert_relative_eq!(S12, 127516405431022.0, epsilon = 0.5);

    // An incapable line which can't take distance as input
    let line = GeodesicLine::new(&geod, 1.0, 2.0, 90.0, Some(caps::LATITUDE), None, None);
    let (a12, _lat2, _lon2, _azi2, _s12, _m12, _M12, _M21, _S12) =
        line._gen_position(false, 1000.0, caps::CAP_NONE);
    assert!(a12.is_nan());
}

#[test]
fn test_std_geodesic_geodsolve84() {
    // Tests for python implementation to check fix for range errors with
    // {fmod,sin,cos}(inf) (includes GeodSolve84 - GeodSolve91).
    let geod = Geodesic::wgs84();
    let (lat2, lon2, azi2) = geod.direct(0.0, 0.0, 90.0, f64::INFINITY);
    assert!(lat2.is_nan());
    assert!(lon2.is_nan());
    assert!(azi2.is_nan());
    let (lat2, lon2, azi2) = geod.direct(0.0, 0.0, 90.0, f64::NAN);
    assert!(lat2.is_nan());
    assert!(lon2.is_nan());
    assert!(azi2.is_nan());
    let (lat2, lon2, azi2) = geod.direct(0.0, 0.0, f64::INFINITY, 1000.0);
    assert!(lat2.is_nan());
    assert!(lon2.is_nan());
    assert!(azi2.is_nan());
    let (lat2, lon2, azi2) = geod.direct(0.0, 0.0, f64::NAN, 1000.0);
    assert!(lat2.is_nan());
    assert!(lon2.is_nan());
    assert!(azi2.is_nan());
    let (lat2, lon2, azi2) = geod.direct(0.0, f64::INFINITY, 90.0, 1000.0);
    assert_eq!(lat2, 0.0);
    assert!(lon2.is_nan());
    assert_eq!(azi2, 90.0);
    let (lat2, lon2, azi2) = geod.direct(0.0, f64::NAN, 90.0, 1000.0);
    assert_eq!(lat2, 0.0);
    assert!(lon2.is_nan());
    assert_eq!(azi2, 90.0);
    let (lat2, lon2, azi2) = geod.direct(f64::INFINITY, 0.0, 90.0, 1000.0);
    assert!(lat2.is_nan());
    assert!(lon2.is_nan());
    assert!(azi2.is_nan());
    let (lat2, lon2, azi2) = geod.direct(f64::NAN, 0.0, 90.0, 1000.0);
    assert!(lat2.is_nan());
    assert!(lon2.is_nan());
    assert!(azi2.is_nan());
}

// *_geodtest_* tests are based on Karney's GeodTest*.dat test datasets.
// A description of these files' content can be found at:
//     https://geographiclib.sourceforge.io/html/geodesic.html#testgeod
// Here are some key excerpts...
//    This consists of a set of geodesics for the WGS84 ellipsoid.
//     Each line of the test set gives 10 space delimited numbers
//         latitude at point 1, lat1 (degrees, exact)
//         longitude at point 1, lon1 (degrees, always 0)
//         azimuth at point 1, azi1 (clockwise from north in degrees, exact)
//         latitude at point 2, lat2 (degrees, accurate to 10−18 deg)
//         longitude at point 2, lon2 (degrees, accurate to 10−18 deg)
//         azimuth at point 2, azi2 (degrees, accurate to 10−18 deg)
//         geodesic distance from point 1 to point 2, s12 (meters, exact)
//         arc distance on the auxiliary sphere, a12 (degrees, accurate to 10−18 deg)
//         reduced length of the geodesic, m12 (meters, accurate to 0.1 pm)
//         the area under the geodesic, S12 (m2, accurate to 1 mm2)

static FULL_TEST_PATH: &str = "test_fixtures/test_data_unzipped/GeodTest.dat";
static SHORT_TEST_PATH: &str = "test_fixtures/test_data_unzipped/GeodTest-short.dat";
static BUILTIN_TEST_PATH: &str = "test_fixtures/GeodTest-100.dat";
fn test_input_path() -> &'static str {
    if cfg!(feature = "test_full") {
        FULL_TEST_PATH
    } else if cfg!(feature = "test_short") {
        SHORT_TEST_PATH
    } else {
        BUILTIN_TEST_PATH
    }
}

fn geodtest_basic<T>(path: &str, f: T)
where
    T: Fn(usize, &(f64, f64, f64, f64, f64, f64, f64, f64, f64, f64)),
{
    let dir_base = std::env::current_dir().expect("Failed to determine current directory");
    let path_base = dir_base.as_path();
    let pathbuf = std::path::Path::new(path_base).join(path);
    let path = pathbuf.as_path();
    let file = match std::fs::File::open(path) {
        Ok(val) => val,
        Err(_error) => {
            let path_str = path
                .to_str()
                .expect("Failed to convert GeodTest path to string during error reporting");
            panic!("Failed to open test input file. Run `script/download-test-data.sh` to download test input to: {}\nFor details see https://geographiclib.sourceforge.io/html/geodesic.html#testgeod", path_str)
        }
    };
    let reader = std::io::BufReader::new(file);
    reader.lines().enumerate().for_each(|(i, line)| {
        let line_safe = line.expect("Failed to read line");
        let items: Vec<f64> = line_safe
            .split(' ')
            .enumerate()
            .map(|(j, item)| match item.parse::<f64>() {
                Ok(parsed) => parsed,
                Err(_error) => {
                    panic!("Error parsing item {} on line {}: {}", j + 1, i + 1, item)
                }
            })
            .collect();
        assert_eq!(items.len(), 10);
        let tuple = (
            items[0], items[1], items[2], items[3], items[4], items[5], items[6], items[7],
            items[8], items[9],
        );
        f(i + 1, &tuple); // report 1-based line number rather than 0-based
    });
}

#[test]
fn test_geodtest_geodesic_direct12() {
    let g = std::sync::Arc::new(std::sync::Mutex::new(Geodesic::wgs84()));

    geodtest_basic(
        test_input_path(),
        |_line_num, &(lat1, lon1, azi1, lat2, lon2, azi2, s12, a12, m12, S12)| {
            let g = g.lock().unwrap();
            let (lat2_out, lon2_out, azi2_out, m12_out, _M12_out, _M21_out, S12_out, a12_out) =
                g.direct(lat1, lon1, azi1, s12);
            assert_relative_eq!(lat2, lat2_out, epsilon = 1e-13);
            assert_relative_eq!(lon2, lon2_out, epsilon = 2e-8);
            assert_relative_eq!(azi2, azi2_out, epsilon = 2e-8);
            assert_relative_eq!(m12, m12_out, epsilon = 9e-9);
            assert_relative_eq!(S12, S12_out, epsilon = 2e4); // Note: unreasonable tolerance
            assert_relative_eq!(a12, a12_out, epsilon = 9e-14);
        },
    );
}

#[test]
fn test_geodtest_geodesic_direct21() {
    let g = std::sync::Arc::new(std::sync::Mutex::new(Geodesic::wgs84()));

    geodtest_basic(
        test_input_path(),
        |_line_num, &(lat1, lon1, azi1, lat2, lon2, azi2, s12, a12, m12, S12)| {
            let g = g.lock().unwrap();
            // Reverse some values for 2->1 instead of 1->2
            let (lat1, lon1, azi1, lat2, lon2, azi2, s12, a12, m12, S12) =
                (lat2, lon2, azi2, lat1, lon1, azi1, -s12, -a12, -m12, -S12);
            let (lat2_out, lon2_out, azi2_out, m12_out, _M12_out, _M21_out, S12_out, a12_out) =
                g.direct(lat1, lon1, azi1, s12);
            assert_relative_eq!(lat2, lat2_out, epsilon = 8e-14);
            assert_relative_eq!(lon2, lon2_out, epsilon = 4e-6);
            assert_relative_eq!(azi2, azi2_out, epsilon = 4e-6);
            assert_relative_eq!(m12, m12_out, epsilon = 1e-8);
            assert_relative_eq!(S12, S12_out, epsilon = 3e6); // Note: unreasonable tolerance
            assert_relative_eq!(a12, a12_out, epsilon = 9e-14);
        },
    );
}

#[test]
fn test_geodtest_geodesic_inverse12() {
    let g = std::sync::Arc::new(std::sync::Mutex::new(Geodesic::wgs84()));

    geodtest_basic(
        test_input_path(),
        |line_num, &(lat1, lon1, azi1, lat2, lon2, azi2, s12, a12, m12, S12)| {
            let g = g.lock().unwrap();
            let (s12_out, azi1_out, azi2_out, m12_out, _M12_out, _M21_out, S12_out, a12_out) =
                g.inverse(lat1, lon1, lat2, lon2);
            assert_relative_eq!(s12, s12_out, epsilon = 8e-9);
            assert_relative_eq!(azi1, azi1_out, epsilon = 2e-2);
            assert_relative_eq!(azi2, azi2_out, epsilon = 2e-2);
            assert_relative_eq!(m12, m12_out, epsilon = 5e-5);
            // Our area calculation differs significantly (~1e7) from the value in GeodTest.dat for
            // line 400001, BUT our value also perfectly matches the value returned by GeographicLib
            // (C++) 1.51. Here's the problem line, for reference:
            // 4.199535552987 0 90 -4.199535552987 179.398106343454992238 90 19970505.608097404994 180 0
            if line_num != 400001 {
                assert_relative_eq!(S12, S12_out, epsilon = 3e10); // Note: unreasonable tolerance
            }
            assert_relative_eq!(a12, a12_out, epsilon = 2e-10);
        },
    );
}

#[test]
fn test_turnaround() {
    let g = Geodesic::wgs84();

    let start = (0.0, 0.0);
    let destination = (0.0, 1.0);

    let (distance, azi1, _, _) = g.inverse(start.0, start.1, destination.0, destination.1);

    // Confirm that we've gone due-east
    assert_eq!(azi1, 90.0);

    // Turn around by adding 180 degrees to the azimuth
    let turn_around = azi1 + 180.0;

    // Confirm that turn around is due west
    assert_eq!(turn_around, 270.0);

    // Test that we can turn around and get back to the starting point.
    let (lat, lon) = g.direct(destination.0, destination.1, turn_around, distance);
    assert_relative_eq!(lat, start.0, epsilon = 1.0e-3);
    assert_relative_eq!(lon, start.1, epsilon = 1.0e-3);
}
