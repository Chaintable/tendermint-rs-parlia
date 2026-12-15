use std::convert::TryFrom;

#[test]
fn parlia_timestamp_preserves_nanos_and_rejects_out_of_range_values() {
    use tendermint::Time;
    use tendermint_proto::google::protobuf::Timestamp;

    let timestamp = Timestamp {
        seconds: 1_700_000_000,
        nanos: 123_456_789,
    };
    let time = Time::try_from(timestamp.clone()).unwrap();
    assert_eq!(Timestamp::from(time), timestamp);
    assert!(Time::try_from(Timestamp {
        seconds: 0,
        nanos: -1,
    })
    .is_err());
    assert!(Time::try_from(Timestamp {
        seconds: i64::MAX,
        nanos: 1_000_000_000,
    })
    .is_err());
}
