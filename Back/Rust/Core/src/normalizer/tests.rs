
use super::normalize_name;

#[cfg(test)]
mod tests {
    use super::normalize_name;

    #[test]
    fn converts_to_lowercase() {
        assert_eq!(
            normalize_name("MONITOR ASUS IPS"),
            "monitor asus ips"
        );
    }

    #[test]
    fn removes_extra_spaces() {
        assert_eq!(
            normalize_name("  ASUS PRIME B450  "),
            "asus prime b450"
        );
    }

    #[test]
    fn normalizes_accents() {
        assert_eq!(
            normalize_name("Teclado retroiluminado NOGA"),
            "teclado retroiluminado noga"
        );

        assert_eq!(
            normalize_name("Placa Gráfica GeForce"),
            "placa grafica geforce"
        );
    }

    #[test]
    fn normalizes_inches() {
        assert_eq!(
            normalize_name("Monitor 24\" IPS"),
            "monitor 24 pulgadas ips"
        );

        assert_eq!(
            normalize_name("Monitor 24″ IPS"),
            "monitor 24 pulgadas ips"
        );

        assert_eq!(
            normalize_name("Monitor 24'' IPS"),
            "monitor 24 pulgadas ips"
        );
    }

    #[test]
    fn preserves_technical_specifications() {
        assert_eq!(
            normalize_name("RTX 4060 Ti 8GB DDR5"),
            "rtx 4060 ti 8gb ddr5"
        );

        assert_eq!(
            normalize_name("SSD M.2 NVMe 1TB"),
            "ssd m.2 nvme 1tb"
        );

        assert_eq!(
            normalize_name("Procesador Ryzen 5 5600X"),
            "procesador ryzen 5 5600x"
        );
    }

    #[test]
    fn handles_empty_string() {
        assert_eq!(normalize_name(""), "");
    }

    #[test]
    fn handles_only_spaces() {
        assert_eq!(normalize_name("     "), "");
    }

    #[test]
    fn normalizes_complete_product_name() {
        assert_eq!(
            normalize_name("  MONITOR ASUS 24\" IPS FULL HD  "),
            "monitor asus 24 pulgadas ips full hd"
        );
    }

    #[test]
    fn preserves_hyphens_and_special_identifiers() {
        assert_eq!(
            normalize_name("Fuente 750W 80-Plus Gold USB-C"),
            "fuente 750w 80-plus gold usb-c"
        );
    }
}
