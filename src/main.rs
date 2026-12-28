// Average Emissions per Page View (gCO2e) = ([(OPDC × (1 - Green Hosting Factor) + EMDC) + (OPN + EMN)
// + (OPUD + EMUD)] × New Visitor Ratio) + ([(OPDC × (1 - Green Hosting Factor) + EMDC) + (OPN
// + EMN) + (OPUD + EMUD)] × Return Visitor Ratio × (1 - Data Cache Ratio))

fn get_average_emissions_per_page_view() -> i32 {
    let operational_emissions_data_centers = 0;
    let operational_emissions_networks = 0;
    let operational_emissions_user_devices = 0;

    let embodied_emissions_data_centers = 0;
    let embodied_emissions_networks = 0;
    let embodied_emissions_user_devices = 0;

    let green_hosting_factor = 0;
    let new_visitor_ratio = 1;
    let return_visitor_ratio = 1;
    let data_cache_ratio = 1;

    //

    let dc = operational_emissions_data_centers * (1 - green_hosting_factor)
        + embodied_emissions_data_centers;
    let n = operational_emissions_networks + embodied_emissions_networks;
    let ud = operational_emissions_user_devices + embodied_emissions_user_devices;
    let dc_n_ud = (dc + n + ud) * new_visitor_ratio;

    let new_visitor = dc_n_ud * new_visitor_ratio;
    let return_visitor = dc_n_ud * return_visitor_ratio * (1 - data_cache_ratio);

    return new_visitor + return_visitor;
}

fn main() {
    println!("Result: {}", get_average_emissions_per_page_view());
}
