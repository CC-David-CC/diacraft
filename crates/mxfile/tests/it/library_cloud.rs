//! Public issue #32: what the reader marks of the cloud icon libraries' shapes that DiaCraft draws as its generic cloud masters.
//! The names are the import keys of the key table and appear in these tests as the data a file holds; no key is shown by the program.
//!
//! The reader makes the shape as S-R13's stand-in and marks it with the master the table names. An icon-carrying shape (`resourceIcon`, `productIcon`, `group`) is looked up by `shape|icon`, then
//! by the icon alone when it is a library name, then by the shape; a cell with members is a group and no master's instance.
//!
//! Adds the rows of and the vector the last section: the Kubernetes palette's two shapes, each by its `prIcon`, and the other cloud libraries.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_mxfile::{Limits, Read, library, read};

fn model(cells: &str) -> String {
    format!(
        "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\" pageScale=\"1\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
    )
}

/// A vertex `id` under `parent`, 78 by 78 px.
fn vtx(id: &str, parent: &str, style: &str, value: &str, x: f64, y: f64) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"78\" height=\"78\" as=\"geometry\"/></mxCell>"
    )
}

fn read_cells(cells: &str) -> Read {
    read(model(cells).as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("refused: {e:?}"))
}

fn top(read: &Read) -> Vec<Arc<Shape>> {
    read.doc.pages.get(0).map(|p| p.shapes.iter().cloned().collect()).unwrap_or_default()
}

/// The rows of a shape's own `User` section, by name.
fn user(shape: &Shape) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "User") {
        for row in &section.rows {
            let value = row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
            out.insert(row.name.as_deref().unwrap_or("").to_owned(), value);
        }
    }
    out
}

fn count(read: &Read, class: &str) -> (u64, Vec<String>) {
    read.report.warnings.get(class).map_or((0, Vec::new()), |n| (n.count, n.cases.clone()))
}

const MASTER: &str = "library_master";
const TEXT: &str = "library_master_text";

/// The master the first shape of `cells` is marked for.
fn marked(cells: &str) -> Option<String> {
    user(&top(&read_cells(cells))[0]).get(MASTER).cloned()
}

/// A resource icon is looked up by its icon, and the shape keeps both names and its label below its box as its own place.
#[test]
fn dlib_v13_a_resource_icon_is_marked_for_the_master_its_icon_names() {
    let style = "shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.lambda;fillColor=#ED7100;strokeColor=#ffffff;verticalLabelPosition=bottom;verticalAlign=top;aspect=fixed;";
    let read = read_cells(&vtx("a", "1", style, "Resize", 0.0, 0.0));
    let shapes = top(&read);
    assert_eq!(shapes.len(), 1);
    let user = user(&shapes[0]);
    assert_eq!(user.get(MASTER).map(String::as_str), Some("cloud-compute.serverless-functions"));
    assert_eq!(user.get(TEXT).map(String::as_str), Some("own"), "the label is below the box");
    assert_eq!(user.get("drawio_shape").map(String::as_str), Some("mxgraph.aws4.resourceIcon"));
    assert_eq!(user.get("drawio_icon").map(String::as_str), Some("mxgraph.aws4.lambda"));
    assert_eq!(user.get("drawio_icon_key").map(String::as_str), Some("resIcon"));
    // The row that served is the icon's: it is counted by its key, as drawn and not as a stand-in.
    assert_eq!(count(&read, "drawio_library_shape_drawn"), (1, vec!["mxgraph.aws4.lambda 1".to_owned()]));
    assert_eq!(count(&read, "drawio_shape_approximated"), (0, Vec::new()));
}

/// The same row serves a name as an icon and as a shape; a name with no row is a stand-in.
#[test]
fn dlib_v14_one_row_serves_a_name_as_an_icon_and_as_a_shape() {
    assert_eq!(
        marked(&vtx("a", "1", "shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.s3;", "", 0.0, 0.0)).as_deref(),
        Some("cloud-storage.storage")
    );
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.aws4.s3;", "", 0.0, 0.0)).as_deref(), Some("cloud-storage.storage"));
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.aws4.lambda_function;", "", 0.0, 0.0)).as_deref(), Some("cloud-compute.serverless-function"));
    for none in ["gear", "identity_and_access_management", "bedrock", "ecs_task", "no_such_name"] {
        let read = read_cells(&vtx("a", "1", &format!("shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.{none};"), "", 0.0, 0.0));
        let shapes = top(&read);
        let user = user(&shapes[0]);
        assert_eq!(user.get(MASTER), None, "{none} is a stand-in");
        assert_eq!(user.get("drawio_icon").map(String::as_str), Some(format!("mxgraph.aws4.{none}").as_str()), "{none}");
        assert_eq!(count(&read, "drawio_library_shape_drawn"), (0, Vec::new()), "{none}");
        assert_eq!(count(&read, "drawio_shape_approximated").0, 1, "{none}");
    }
}

/// The icon's row wins over the shape's, and the product icon and the group icon are looked up as the resource icon is.
#[test]
fn dlib_r8_an_icon_found_by_the_lookup_order_wins_over_the_shape() {
    // A shape with a row of its own, whose icon names another row: the icon's.
    assert_eq!(
        marked(&vtx("a", "1", "shape=mxgraph.aws4.s3;resIcon=mxgraph.aws4.lambda;", "", 0.0, 0.0)).as_deref(),
        Some("cloud-compute.serverless-functions")
    );
    // An icon that is no library name does not look itself up: the shape's row serves.
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.aws4.s3;resIcon=lambda;", "", 0.0, 0.0)).as_deref(), Some("cloud-storage.storage"));
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.aws4.resourceIcon;resIcon=lambda;", "", 0.0, 0.0)), None);
    for (shape, key) in [("productIcon", "prIcon"), ("resourceIcon", "resIcon")] {
        let style = format!("shape=mxgraph.aws4.{shape};{key}=mxgraph.aws4.sqs;");
        assert_eq!(marked(&vtx("a", "1", &style, "", 0.0, 0.0)).as_deref(), Some("cloud-integration.message-queue-service"), "{style}");
    }
    for shape in ["group", "groupCenter"] {
        let style = format!("shape=mxgraph.aws4.{shape};grIcon=mxgraph.aws4.group_security_group;container=1;");
        assert_eq!(marked(&vtx("a", "1", &style, "", 0.0, 0.0)).as_deref(), Some("cloud-groups.security-group"), "{style}");
    }
    // The same through the table.
    let row = library::find("mxgraph.aws4.productIcon", Some("mxgraph.aws4.eks")).expect("the icon's row");
    assert_eq!((row.key, row.target), ("mxgraph.aws4.eks", "cloud-containers.managed-container-orchestration"));
    assert_eq!(library::find("mxgraph.aws4.resourceIcon", None), None, "the icon-carrying shape has no row of its own");
}

/// A group cell with members stays a group; with none, it is the master of its icon.
#[test]
fn dlib_v15_a_group_with_members_stays_a_group_and_an_empty_one_is_the_master() {
    let group = "shape=mxgraph.aws4.group;grIcon=mxgraph.aws4.group_security_group;container=1;";
    let with = [vtx("g", "1", group, "Web tier", 0.0, 0.0), vtx("m1", "g", "", "", 5.0, 5.0), vtx("m2", "g", "", "", 40.0, 5.0)].concat();
    let read = read_cells(&with);
    let shapes = top(&read);
    assert_eq!(shapes.len(), 1, "one group on the page");
    assert_eq!(shapes[0].children.iter().count(), 2, "with its two members");
    assert_eq!(user(&shapes[0]).get(MASTER), None, "no master: it is a group");
    assert_eq!(count(&read, "drawio_library_shape_drawn"), (0, Vec::new()));
    assert_eq!(count(&read, "drawio_shape_approximated").0, 1, "the frame is the stand-in");
    // Its icon's name is kept as for any stand-in.
    assert_eq!(user(&shapes[0]).get("drawio_icon").map(String::as_str), Some("mxgraph.aws4.group_security_group"));
    assert_eq!(user(&shapes[0]).get("drawio_icon_key").map(String::as_str), Some("grIcon"));
    // The same cell with no member.
    assert_eq!(marked(&vtx("g", "1", group, "", 0.0, 0.0)).as_deref(), Some("cloud-groups.security-group"));
}

/// Aws3: the older palette's hand rows and joined rows; `android` is a company's mark and stays a stand-in.
#[test]
fn dlib_r25_the_older_palettes_rows_are_marked_and_a_mark_of_a_company_is_not() {
    assert_eq!(
        marked(&vtx("a", "1", "shape=mxgraph.aws3.dynamo_db;", "", 0.0, 0.0)).as_deref(),
        Some("cloud-databases.key-value-and-document-database")
    );
    for (name, master) in [
        ("ec2_compute_container", "cloud-containers.container-service"),
        ("virtual_private_cloud", "cloud-networking.virtual-network"),
        ("mysql_db_instance", "cloud-databases.relational-database-instance"),
        ("sqs", "cloud-integration.message-queue-service"),
    ] {
        assert_eq!(marked(&vtx("a", "1", &format!("shape=mxgraph.aws3.{name};"), "", 0.0, 0.0)).as_deref(), Some(master), "{name}");
    }
    let read = read_cells(&vtx("a", "1", "shape=mxgraph.aws3.android;", "", 0.0, 0.0));
    assert_eq!(user(&top(&read)[0]).get(MASTER), None);
    assert_eq!(count(&read, "drawio_shape_approximated").0, 1);
}

/// The hand rows of the table name the masters the spec gives, whatever a join would say, and every group row is reached by its icon.
#[test]
fn dlib_r25_the_hand_rows_are_the_specs() {
    let aws4 = [
        ("s3", "cloud-storage.storage"),
        ("addon", "cloud-security.add-on"),
        ("instance2", "cloud-compute.instance"),
        ("cloudwatch_2", "cloud-management.monitoring"),
        ("sqs", "cloud-integration.message-queue-service"),
        ("sns", "cloud-integration.notification-service"),
        ("external_sdk", "cloud-devtools.sdk"),
        ("internet", "cloud.internet"),
        ("ecs", "cloud-containers.container-service"),
        ("ecr", "cloud-containers.container-registry"),
        ("organizations_account", "cloud-management.account"),
        ("aws_backup_vault_lock", "cloud-storage.backup-vault"),
        ("iot_thing_plc", "cloud-iot.generic-thing"),
        ("transit_gateway_attachment", "cloud-networking.transit-gateway"),
        ("quicksight", "cloud-analytics.business-intelligence-dashboards"),
        ("simple_notification_service", "cloud-integration.notification-service"),
        ("eks", "cloud-containers.managed-container-orchestration"),
        ("rds_mysql_instance", "cloud-databases.relational-database-instance"),
        ("vpc", "cloud-networking.virtual-network"),
        ("group_aws_cloud", "cloud-groups.cloud"),
        ("group_aws_cloud_alt", "cloud-groups.cloud-2"),
        ("group_region", "cloud-groups.region"),
        ("group_availability_zone", "cloud-groups.availability-zone"),
        ("group_vpc", "cloud-groups.virtual-network"),
        ("group_vpc2", "cloud-groups.virtual-network"),
        ("group_security_group", "cloud-groups.security-group"),
        ("group_subnet", "cloud-groups.subnet"),
        ("group_public_subnet", "cloud-groups.public-subnet"),
        ("group_private_subnet", "cloud-groups.private-subnet"),
        ("group_account", "cloud-groups.generic-group"),
        ("group_aws_step_functions_workflow", "cloud-groups.workflow"),
        ("group_on_premise", "cloud-groups.corporate-data-center"),
        ("group_corporate_data_center", "cloud-groups.corporate-data-center"),
        ("group_auto_scaling_group", "cloud-groups.auto-scaling-group"),
        ("group_spot_fleet", "cloud-groups.spot-instance-fleet"),
        ("group_elastic_beanstalk", "cloud-groups.application-platform-environment"),
        ("group_ec2_instance_contents", "cloud-groups.instance-contents"),
    ];
    for (name, master) in aws4 {
        let key = format!("mxgraph.aws4.{name}");
        let shape = if name.starts_with("group_") { "mxgraph.aws4.group" } else { "mxgraph.aws4.resourceIcon" };
        let row = library::find(shape, Some(&key)).unwrap_or_else(|| panic!("no row {name}"));
        assert_eq!((row.key, row.target, row.kind, row.when), (key.as_str(), master, library::Kind::Master, None), "{name}");
        assert_eq!(library::find(&key, None), Some(row), "{name} as a shape");
    }
    // The sample's other names of its things, and the names no row serves.
    let row = library::find("mxgraph.aws4.lambda", None).expect("lambda");
    assert_eq!(row.target, "cloud-compute.serverless-functions");
    for none in ["gear", "identity_and_access_management", "bedrock", "ecs_task", "resourceIcon", "productIcon", "group", "groupCenter"] {
        assert_eq!(library::find(&format!("mxgraph.aws4.{none}"), None), None, "{none} is a stand-in");
    }
    assert_eq!(library::find("mxgraph.Aws4.s3", None), None, "case as written");
}

/// The joined rows are those of the spec's Appendix A, as many as it lists (336 and 168) with the hand rows that the join misses (36 and 5).
#[test]
fn dlib_r25_the_table_holds_the_joined_rows_and_the_hand_rows_of_each_palette() {
    let of = |begins: &str| library::rows().iter().filter(|r| r.key.starts_with(begins)).count();
    assert_eq!(of("mxgraph.aws4."), 372);
    assert_eq!(of("mxgraph.aws3."), 173);
    assert!(library::rows().iter().filter(|r| r.key.starts_with("mxgraph.aws")).all(|r| r.kind == library::Kind::Master && r.when.is_none()));
    // A few joined names, as the join made them.
    for (key, master) in [
        ("mxgraph.aws4.a1_instance", "cloud-compute.arm-instance"),
        ("mxgraph.aws4.workspaces", "cloud-apps-media.virtual-desktops"),
        ("mxgraph.aws4.z1d_instance", "cloud-compute.high-frequency-instance"),
        ("mxgraph.aws3.api_gateway", "cloud-networking.api-gateway"),
        ("mxgraph.aws3.x_ray", "cloud-devtools.distributed-tracing"),
    ] {
        assert_eq!(library::find(key, None).map(|r| r.target), Some(master), "{key}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ and the other icon sets

/// The 39 values of the Kubernetes palette's `prIcon`, as the spec lists them.
const KUBE_VALUES: [&str; 39] = [
    "api",
    "c_c_m",
    "c_m",
    "cm",
    "control_plane",
    "crb",
    "crd",
    "c_role",
    "cronjob",
    "deploy",
    "ds",
    "ep",
    "etcd",
    "group",
    "hpa",
    "ing",
    "job",
    "k_proxy",
    "kubelet",
    "limits",
    "netpol",
    "node",
    "ns",
    "pod",
    "psp",
    "pv",
    "pvc",
    "quota",
    "rb",
    "role",
    "rs",
    "sa",
    "sc",
    "sched",
    "secret",
    "sts",
    "svc",
    "user",
    "vol",
];

/// An icon of the Kubernetes palette is looked up by its shape and its `prIcon`, and the shape keeps both names and the key that held the icon; a value that is none of the 39, and a
/// shape with no icon, is a stand-in.
#[test]
fn dlib_v16_a_kubernetes_icon_is_marked_for_the_master_its_value_names() {
    let style = "shape=mxgraph.kubernetes.icon2;prIcon=c_role;fillColor=#2875E2;strokeColor=#ffffff;verticalLabelPosition=bottom;verticalAlign=top;";
    let read = read_cells(&vtx("a", "1", style, "Admin", 0.0, 0.0));
    let shapes = top(&read);
    assert_eq!(shapes.len(), 1);
    let kept = user(&shapes[0]);
    assert_eq!(kept.get(MASTER).map(String::as_str), Some("kubernetes.c-role"));
    assert_eq!(kept.get(TEXT).map(String::as_str), Some("own"), "the label is below the box");
    assert_eq!(kept.get("drawio_shape").map(String::as_str), Some("mxgraph.kubernetes.icon2"));
    assert_eq!(kept.get("drawio_icon").map(String::as_str), Some("c_role"));
    assert_eq!(kept.get("drawio_icon_key").map(String::as_str), Some("prIcon"));
    assert_eq!(count(&read, "drawio_library_shape_drawn").0, 1);
    assert_eq!(count(&read, "drawio_shape_approximated"), (0, Vec::new()));
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.kubernetes.icon;prIcon=pod;", "", 0.0, 0.0)).as_deref(), Some("kubernetes.pod"));
    for none in ["banana", "control", "Pod"] {
        let read = read_cells(&vtx("a", "1", &format!("shape=mxgraph.kubernetes.icon;prIcon={none};"), "", 0.0, 0.0));
        assert_eq!(user(&top(&read)[0]).get(MASTER), None, "{none:?} is a stand-in");
        assert_eq!(count(&read, "drawio_shape_approximated").0, 1, "{none:?}");
    }
    for bare in ["mxgraph.kubernetes.icon", "mxgraph.kubernetes.icon2"] {
        let read = read_cells(&vtx("a", "1", &format!("shape={bare};"), "", 0.0, 0.0));
        assert_eq!(user(&top(&read)[0]).get(MASTER), None, "{bare} with no icon is a stand-in");
    }
}

/// The 39 values, each on the two shapes, with the master of the same name with `_` written `-`, and no other row of the palette.
#[test]
fn dlib_r27_the_kubernetes_palettes_rows_are_the_specs() {
    for value in KUBE_VALUES {
        let master = format!("kubernetes.{}", value.replace('_', "-"));
        for shape in ["mxgraph.kubernetes.icon", "mxgraph.kubernetes.icon2"] {
            let row = library::find(shape, Some(value)).unwrap_or_else(|| panic!("no row {shape}|{value}"));
            assert_eq!(
                (row.key, row.target, row.kind, row.when),
                (format!("{shape}|{value}").as_str(), master.as_str(), library::Kind::Master, None),
                "{value}"
            );
        }
    }
    assert_eq!(KUBE_VALUES.len(), 39);
    assert_eq!(library::rows().iter().filter(|r| r.key.starts_with("mxgraph.kubernetes.")).count(), 78, "no row but these");
    for (value, master) in [
        ("c_c_m", "kubernetes.c-c-m"),
        ("c_role", "kubernetes.c-role"),
        ("k_proxy", "kubernetes.k-proxy"),
        ("control_plane", "kubernetes.control-plane"),
    ] {
        assert_eq!(library::find("mxgraph.kubernetes.icon", Some(value)).map(|r| r.target), Some(master), "{value}");
    }
    assert_eq!(library::find("mxgraph.kubernetes.icon", None), None, "the shape has no row of its own");
    assert_eq!(library::find("mxgraph.kubernetes.icon", Some("control")), None, "the set has no file for control");
    assert_eq!(library::find("mxgraph.Kubernetes.icon", Some("pod")), None, "case as written");
}

/// The rows of the second and third cloud libraries and of the management library: the hand rows first, then Appendix A's joined rows, and the names that stay stand-ins.
#[test]
fn dlib_r26_the_other_cloud_libraries_rows_are_the_specs() {
    let of = |begins: &str| library::rows().iter().filter(|r| r.key.starts_with(begins)).count();
    assert_eq!((of("mxgraph.azure."), of("mxgraph.gcp2."), of("mxgraph.mscae.")), (23, 9, 2));
    assert!(
        library::rows()
            .iter()
            .filter(|r| ["mxgraph.azure.", "mxgraph.gcp2.", "mxgraph.mscae."].iter().any(|b| r.key.starts_with(b)))
            .all(|r| r.kind == library::Kind::Master && r.when.is_none())
    );
    for (name, master) in [
        ("laptop", "computers.laptop"),
        ("computer", "computers.pc"),
        ("tablet", "computers.tablet-device"),
        ("queue_generic", "cloud-integration.queue"),
        ("storage_table", "cloud-storage.table-storage"),
        ("user", "cloud.user"),
        ("automation", "cloud-management.automation"),
        ("azure_active_directory", "cloud-security.identity-directory"),
        ("virtual_machine", "cloud-compute.virtual-machine"),
        ("virtual_network", "cloud-networking.virtual-network"),
    ] {
        let key = format!("mxgraph.azure.{name}");
        assert_eq!(library::find(&key, None).map(|r| (r.key, r.target)), Some((key.as_str(), master)), "{name}");
    }
    for none in ["git_repository", "cloud_services_configuration_file", "github_code", "script_file", "startup_task"] {
        assert_eq!(library::find(&format!("mxgraph.azure.{none}"), None), None, "{none} is a stand-in");
    }
    for (icon, master) in [
        ("compute_engine", "cloud-compute.virtual-machines"),
        ("cloud_router", "cloud-networking.router"),
        ("container_engine", "cloud-containers.managed-container-orchestration"),
        ("cloud_run", "cloud-containers.serverless-containers"),
        ("container_builder", "cloud-devtools.build-service"),
        ("trace", "cloud-devtools.distributed-tracing"),
        ("cloud_load_balancing", "cloud-networking.load-balancing"),
        ("app_engine", "cloud-compute.application-platform"),
    ] {
        let row = library::find("mxgraph.gcp2.hexIcon", Some(icon)).unwrap_or_else(|| panic!("no row {icon}"));
        assert_eq!((row.key, row.target), (format!("mxgraph.gcp2.hexIcon|{icon}").as_str(), master), "{icon}");
    }
    for none in ["firebase", "google_cloud_platform"] {
        assert_eq!(library::find("mxgraph.gcp2.hexIcon", Some(none)), None, "{none} is a mark and a stand-in");
    }
    assert_eq!(library::find("mxgraph.gcp2.hexIcon", None), None);
    assert_eq!(library::find("mxgraph.gcp2.search", None).map(|r| r.target), Some("cloud.search"));
    assert_eq!(library::find("mxgraph.mscae.alerts", None).map(|r| r.target), Some("cloud-management.alerts"));
    assert_eq!(library::find("mxgraph.mscae.solutions", None).map(|r| r.target), Some("cloud-management.solutions"));
}

/// Added vectors: the reader marks a shape of the second library and of the third, and leaves a stand-in a stand-in.
#[test]
fn dlib_v16_the_reader_marks_the_other_libraries_shapes_for_their_masters() {
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.azure.laptop;", "", 0.0, 0.0)).as_deref(), Some("computers.laptop"));
    assert_eq!(
        marked(&vtx("a", "1", "shape=mxgraph.gcp2.hexIcon;prIcon=compute_engine;", "", 0.0, 0.0)).as_deref(),
        Some("cloud-compute.virtual-machines")
    );
    let read = read_cells(&vtx("a", "1", "shape=mxgraph.azure.git_repository;", "", 0.0, 0.0));
    assert_eq!(user(&top(&read)[0]).get(MASTER), None);
    assert_eq!(count(&read, "drawio_shape_approximated").0, 1);
}

/// For these libraries the icon, when it is a library name with a row, wins over the shape's own row, and an icon of one palette is no icon of another.
#[test]
fn dlib_r8_an_icon_of_a_set_found_by_the_lookup_order_wins_over_the_shape() {
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.azure.laptop;resIcon=mxgraph.azure.user;", "", 0.0, 0.0)).as_deref(), Some("cloud.user"));
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.azure.laptop;resIcon=user;", "", 0.0, 0.0)).as_deref(), Some("computers.laptop"));
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.kubernetes.icon;prIcon=mxgraph.azure.user;", "", 0.0, 0.0)).as_deref(), Some("cloud.user"));
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.kubernetes.icon;prIcon=compute_engine;", "", 0.0, 0.0)), None);
    assert_eq!(marked(&vtx("a", "1", "shape=mxgraph.gcp2.hexIcon;prIcon=pod;", "", 0.0, 0.0)), None);
}

/// E2 for these libraries: a cell with members stays a group, and the same cell with none is the master its icon names.
#[test]
fn a_group_cell_of_an_icon_set_with_members_stays_a_group() {
    for (style, master) in [
        ("shape=mxgraph.kubernetes.icon;prIcon=deploy;container=1;", "kubernetes.deploy"),
        ("shape=mxgraph.gcp2.hexIcon;prIcon=compute_engine;container=1;", "cloud-compute.virtual-machines"),
    ] {
        let with = [vtx("g", "1", style, "Tier", 0.0, 0.0), vtx("m1", "g", "", "", 5.0, 5.0), vtx("m2", "g", "", "", 40.0, 5.0)].concat();
        let read = read_cells(&with);
        let shapes = top(&read);
        assert_eq!(shapes.len(), 1, "{style}");
        assert_eq!(shapes[0].children.iter().count(), 2, "{style}");
        assert_eq!(user(&shapes[0]).get(MASTER), None, "{style}: a group");
        assert_eq!(count(&read, "drawio_library_shape_drawn"), (0, Vec::new()), "{style}");
        assert_eq!(count(&read, "drawio_shape_approximated").0, 1, "{style}");
        assert_eq!(marked(&vtx("g", "1", style, "", 0.0, 0.0)).as_deref(), Some(master), "{style}");
    }
}
