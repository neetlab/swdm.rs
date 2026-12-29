// Average Emissions per Page View (gCO2e) = ([(OPDC × (1 - Green Hosting Factor) + EMDC) + (OPN + EMN)
// + (OPUD + EMUD)] × New Visitor Ratio) + ([(OPDC × (1 - Green Hosting Factor) + EMDC) + (OPN
// + EMN) + (OPUD + EMUD)] × Return Visitor Ratio × (1 - Data Cache Ratio))

// kWh/GB
const OPERATIONAL_ENERGY_INTENSITY_DATA_CENTERS: f64 = 0.055;
const OPERATIONAL_ENERGY_INTENSITY_NETWORKS: f64 = 0.059;
const OPERATIONAL_ENERGY_INTENSITY_USER_DEVICES: f64 = 0.080;
const EMBODIED_ENERGY_INTENSITY_DATA_CENTERS: f64 = 0.012;
const EMBODIED_ENERGY_INTENSITY_NETWORKS: f64 = 0.013;
const EMBODIED_ENERGY_INTENSITY_USER_DEVICES: f64 = 0.081;
const GRID_CARBON_INTENSITY: f64 = 494.0;

pub fn get_average_emissions_per_page_view(data_bytes: i64) -> f64 {
    let data_gigabytes = (data_bytes as f64) / 1e9;

    let operational_energy_data_centers =
        data_gigabytes * OPERATIONAL_ENERGY_INTENSITY_DATA_CENTERS;
    let operational_energy_networks = data_gigabytes * OPERATIONAL_ENERGY_INTENSITY_NETWORKS;
    let operational_energy_user_devices =
        data_gigabytes * OPERATIONAL_ENERGY_INTENSITY_USER_DEVICES;

    let embodied_energy_data_centers = data_gigabytes * EMBODIED_ENERGY_INTENSITY_DATA_CENTERS;
    let embodied_energy_networks = data_gigabytes * EMBODIED_ENERGY_INTENSITY_NETWORKS;
    let embodied_energy_user_devices = data_gigabytes * EMBODIED_ENERGY_INTENSITY_USER_DEVICES;

    let green_hosting_factor = 0.0;
    let new_visitor_ratio = 1.0;
    let return_visitor_ratio = 0.0;
    let data_cache_ratio = 0.0;

    let dc = operational_energy_data_centers * (1.0 - green_hosting_factor)
        + embodied_energy_data_centers;
    let n = operational_energy_networks + embodied_energy_networks;
    let ud = operational_energy_user_devices + embodied_energy_user_devices;
    let dc_n_ud = (dc + n + ud) * new_visitor_ratio;

    let new_visitor_energy = dc_n_ud * new_visitor_ratio;
    let return_visitor_energy = dc_n_ud * return_visitor_ratio * (1.0 - data_cache_ratio);

    let total_energy = new_visitor_energy + return_visitor_energy;
    let total_carbon = total_energy * GRID_CARBON_INTENSITY;

    return total_carbon;
}
