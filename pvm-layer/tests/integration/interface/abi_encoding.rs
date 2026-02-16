use pvm_layer::modules::interface;

#[test]
fn test_encode_boolean_true() {
    let result = true;
    let encoded = interface::encode_bool_result(result);
    
    let mut expected = [0u8; 32];
    expected[31] = 1;
    
    assert_eq!(encoded, expected, "True should be encoded as a 32-byte word with value 1");
}

#[test]
fn test_encode_boolean_false() {
    let result = false;
    let encoded = interface::encode_bool_result(result);
    
    let expected = [0u8; 32];
    
    assert_eq!(encoded, expected, "False should be encoded as a 32-byte word with value 0");
}
