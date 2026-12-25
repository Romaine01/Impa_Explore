use mongodb::Database;
use mongodb::bson::{Document, doc};

use crate::services::guide_destinations::{normalize_location, normalize_place_name};

struct ResearchedDestination {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    description: &'static str,
    location: &'static str,
    category: &'static str,
    activities: &'static str,
    accessibility: &'static str,
    transportation: &'static str,
    safety_reminders: &'static str,
    entrance_information: &'static str,
    published: bool,
    verification_status: &'static str,
    verification_notes: &'static str,
    sources: &'static [&'static str],
}

const VERIFIED_DATE: &str = "2026-12-09";

const IMPASUGONG_DESTINATIONS: &[ResearchedDestination] = &[
    ResearchedDestination {
        slug: "communal-ranch",
        title: "Communal Ranch",
        summary: "Expansive 600-hectare highland cattle and horse pastureland in Barangay Capitan Bayong.",
        description: "Impasug-ong Communal Ranch is a 600-plus hectare highland pastureland in Barangay Capitan Bayong known for rolling green hills, cool mountain winds, open ridgelines, and a scenic pond overlook. Visitors commonly coordinate registration at the municipal tourism center along Sayre Highway before continuing up the interior ranch road.",
        location: "Barangay Capitan Bayong, Impasug-ong, Bukidnon",
        category: "Highland Pasture & Viewpoint",
        activities: "Sightseeing, landscape photography, guided horseback riding, walking trails",
        accessibility: "Interior unpaved and steep road sections from Sayre Highway; accessible via 4x4 vehicle, habal-habal, or high-clearance vehicle depending on weather.",
        transportation: "4x4 vehicle, habal-habal motorcycle, or high-clearance private vehicle",
        safety_reminders: "Early morning visits are recommended before afternoon fog or rain reduces road traction; keep a respectful distance from grazing livestock.",
        entrance_information: "Visitor registration and local environmental clearance are handled onsite or at the Impasug-ong tourism staging center; confirm current rates locally before travel.",
        published: true,
        verification_status: "verified",
        verification_notes: "Verified located in Barangay Capitan Bayong, Impasug-ong; active public highland pasture destination.",
        sources: &[
            "impasugong.com.ph — Municipal heritage & Communal Ranch profile",
            "lakbaypinas.com — Impasug-ong Communal Ranch travel & access overview",
        ],
    },
    ResearchedDestination {
        slug: "panimahawa-ridge",
        title: "Panimahawa Ridge",
        summary: "Sunrise hiking ridge in Barangay Impalutao overlooking highland valleys and morning cloud inversions.",
        description: "Panimahawa Ridge in Barangay Impalutao is a prominent highland ridge trail offering wide-angle views of Bukidnon's river gorges and mountain ranges, frequently visited at dawn for sea-of-clouds formations. Trail access is coordinated with local community basecamp operators and guides in Impalutao.",
        location: "Barangay Impalutao, Impasug-ong, Bukidnon",
        category: "Mountain Ridge Trail",
        activities: "Sunrise trekking, ridge hiking, nature photography",
        accessibility: "Jump-off via Barangay Impalutao (commonly coordinated through Ant Farm Basekamp); steep trail segments require trekking footwear.",
        transportation: "Van, private vehicle, or habal-habal to the Barangay Impalutao jump-off point",
        safety_reminders: "Carry a headlamp for pre-dawn ascents, bring rain protection, and coordinate advance guide slots for weekend or holiday treks.",
        entrance_information: "Trail registration and local guide coordination are required at the Impalutao jump-off; weekend capacity limits may apply.",
        published: true,
        verification_status: "verified",
        verification_notes: "Verified located in Barangay Impalutao, Impasug-ong; active community-coordinated hiking ridge.",
        sources: &[
            "lakbaypinas.com — Panimahawa Ridge Barangay Impalutao trail guide",
            "manakaayugbukid.com — Panimahawa Ridge jump-off & permit coordination notes",
        ],
    },
    ResearchedDestination {
        slug: "cedar",
        title: "CEDAR",
        summary: "Protected reforestation eco-park and waterfall trail sanctuary in Barangay Impalutao.",
        description: "The Center for Ecological Development and Recreation (CEDAR) is a forested ecological sanctuary along Sayre Highway in Barangay Impalutao. Surrounded by tall pine stands and native forest cover, its trail network leads to multiple cascades including Dila Falls, Natigbasan Falls, and Gantungan Falls.",
        location: "Barangay Impalutao (Sayre Highway), Impasug-ong, Bukidnon",
        category: "Forest Eco-Park & Waterfalls",
        activities: "Forest trekking, waterfall visits, nature walks, ecological appreciation",
        accessibility: "Direct highway entrance along Sayre Highway in Barangay Impalutao, followed by unpaved forest footpaths, stream crossings, and stair segments.",
        transportation: "Bus, van, private vehicle, or habal-habal to the Sayre Highway entrance",
        safety_reminders: "Trails and rocks near Dila, Natigbasan, and Gantungan Falls become slippery during rainfall; follow posted ecological conservation rules.",
        entrance_information: "Managed as a protected ecological area; register at the CEDAR entrance gate before entering waterfall trails.",
        published: true,
        verification_status: "verified",
        verification_notes: "Verified located in Barangay Impalutao, Impasug-ong; established DENR/LGU reforestation and waterfall eco-park.",
        sources: &[
            "riley.ph — Bukidnon CEDAR Impalutao waterfall circuit reference",
            "impasugong.com.ph — Impasug-ong eco-tourism highlights",
        ],
    },
    ResearchedDestination {
        slug: "mount-kulago",
        title: "Mount Kulago",
        summary: "Scenic grassland peak near the Bontongon and Dumalaguing highlands overlooking Communal Ranch.",
        description: "Mount Kulago is a distinct grass-covered highland peak rising near the Communal Ranch corridor between Barangays Bontongon and Dumalaguing in Impasug-ong. Its ridgeline ascent offers panoramic views of surrounding Bukidnon valleys, pine forests, and rolling pastures.",
        location: "Barangay Bontongon / Dumalaguing area, Impasug-ong, Bukidnon",
        category: "Mountain Peak & Trekking",
        activities: "Mountain hiking, sunrise trekking, ridge camping",
        accessibility: "Requires foot ascent from local barangay jump-off points reached via habal-habal or 4x4 vehicle.",
        transportation: "Habal-habal or 4x4 vehicle to jump-off point",
        safety_reminders: "Trail access is subject to seasonal grassfire prevention and weather clearances; hike only with authorized local guides and observe Higaonon cultural protocols.",
        entrance_information: "Barangay registration, environmental clearance, and local guide accompaniment are required prior to ascent.",
        published: true,
        verification_status: "verified",
        verification_notes: "Verified in Impasug-ong; reopened following past grassfire recovery subject to local barangay and weather clearance.",
        sources: &[
            "metrocdodev.com — Mount Kulago trail clearance & recovery updates",
            "manakaayugbukid.com — Mount Kulago Impasug-ong trekking guide",
        ],
    },
    ResearchedDestination {
        slug: "rotypeaks-ridge-camp",
        title: "RotyPeaks Ridge Camp",
        summary: "Highland ridge campsite in Barangay Dumalaguing facing the Kitanglad Mountain Range.",
        description: "RotyPeaks Ridge Camp is a privately operated mountain ridge camp in Barangay Dumalaguing, Impasug-ong, offering 360-degree highland vistas toward the Kitanglad Mountain Range, cool pine breezes, and morning cloud views without requiring a multi-hour trek from the drop-off area.",
        location: "Barangay Dumalaguing, Impasug-ong, Bukidnon",
        category: "Ridge Camp & Viewpoint",
        activities: "Overnight camping, cabin stays, sunrise viewing, photography",
        accessibility: "Reached via a long, steep, and bumpy interior mountain road into Barangay Dumalaguing; 4x4 vehicles or experienced local habal-habal riders are strongly advised.",
        transportation: "4x4 vehicle or habal-habal from the Impasug-ong staging area",
        safety_reminders: "Low-clearance sedans are not recommended for the interior Dumalaguing climb, especially after rain; confirm overnight or day-tour reservations ahead of arrival.",
        entrance_information: "Privately operated camp; visitors must confirm access and booking authorization directly with the camp operator or through an arranged tour.",
        published: true,
        verification_status: "verified",
        verification_notes: "Verified in Barangay Dumalaguing, Impasug-ong; privately operated camp with established visitor access.",
        sources: &[
            "rotypeaks.com — RotyPeaks Ridge Camp Dumalaguing location reference",
            "rjdexplorer.com — Impasug-ong RotyPeaks Ridge Camp access report",
        ],
    },
    ResearchedDestination {
        slug: "lovers-lane",
        title: "Lover's Lane",
        summary: "Roadside canyon viewpoint along Sayre Highway overlooking the deep Atugan gorge.",
        description: "Lover's Lane is an accessible roadside scenic stopover along Sayre Highway in Poblacion, Impasug-ong. Positioned above the Atugan Canyon corridor, it offers sweeping views of steep green ravines and distant Bukidnon ridges without requiring an off-road trek.",
        location: "Poblacion (Sayre Highway / Atugan Canyon), Impasug-ong, Bukidnon",
        category: "Roadside Viewpoint",
        activities: "Sightseeing, canyon photography, highway rest stop",
        accessibility: "Directly adjacent to paved Sayre Highway; accessible to standard vehicles, vans, and motorcycles.",
        transportation: "Own vehicle, van, bus stopover, or habal-habal",
        safety_reminders: "Park only in designated roadside pull-off spaces and stay alert for highway traffic along Sayre Highway.",
        entrance_information: "Public roadside viewpoint corridor; check onsite signage for any viewing-deck maintenance notices.",
        published: true,
        verification_status: "verified",
        verification_notes: "Verified along Sayre Highway in Poblacion, Impasug-ong overlooking Atugan Canyon.",
        sources: &[
            "metrocdodev.com — Impasug-ong Lover's Lane viewing deck development reference",
            "riley.ph — Impasug-ong roadside viewpoints overview",
        ],
    },
    ResearchedDestination {
        slug: "kapayawan-ridge",
        title: "Kapayawan Ridge",
        summary: "Open grassland hiking ridge in Barangay Impalutao with panoramic valley views.",
        description: "Kapayawan Ridge is an open highland ridge trail in Barangay Impalutao, Impasug-ong, favored by beginner-to-intermediate trekkers for its rolling green ridgelines, sunrise horizons, and unobstructed views of surrounding Bukidnon valleys.",
        location: "Barangay Impalutao, Impasug-ong, Bukidnon",
        category: "Mountain Ridge Trail",
        activities: "Sunrise hiking, ridge trekking, landscape photography",
        accessibility: "Foot trail accessed from Barangay Impalutao jump-off points with moderate uphill climbs and exposed ridge sections.",
        transportation: "Private vehicle, van, or habal-habal to Barangay Impalutao jump-off",
        safety_reminders: "Ridge paths have minimal shade after sunrise; bring sun protection, drinking water, and trek with a local guide.",
        entrance_information: "Coordinate registration and local guide assignment at the Barangay Impalutao staging point prior to hiking.",
        published: true,
        verification_status: "verified",
        verification_notes: "Verified located in Barangay Impalutao, Impasug-ong.",
        sources: &[
            "lakbaypinas.com — Impasug-ong ridge hiking destinations",
            "rjdexplorer.com — Kapayawan Ridge Impalutao trek notes",
        ],
    },
    ResearchedDestination {
        slug: "atugan-bridge",
        title: "Atugan Bridge",
        summary: "High-span gorge bridge along Sayre Highway in Barangay La Fortuna under active DPWH single-lane traffic control.",
        description: "Atugan Bridge in Barangay La Fortuna, Impasug-ong spans a deep mountain canyon along Sayre Highway and is recognized as one of the highest highway bridges in Mindanao. It serves as an active national highway crossing framed by steep canyon walls.",
        location: "Barangay La Fortuna (Sayre Highway), Impasug-ong, Bukidnon",
        category: "Scenic Highway Landmark",
        activities: "Scenic drive-by viewing from designated canyon overlooks",
        accessibility: "Active Sayre Highway bridge currently subject to DPWH single-lane traffic management and ongoing structural retrofitting/rehabilitation.",
        transportation: "Passable by vehicles under DPWH single-lane traffic advisories",
        safety_reminders: "Do not stop vehicles or walk onto active traffic lanes on the bridge; observe DPWH one-lane traffic controls and view the gorge only from safe roadside overlooks such as Lover's Lane.",
        entrance_information: "Public national highway infrastructure managed by DPWH; expect periodic traffic delays during rehabilitation works.",
        published: true,
        verification_status: "verified",
        verification_notes: "Verified in Barangay La Fortuna, Impasug-ong; DPWH single-lane policy and retrofitting advisory documented.",
        sources: &[
            "inquirer.net — DPWH Atugan Bridge Impasug-ong retrofitting & traffic advisory",
            "mindanews.com — DPWH single-lane traffic management at Atugan Bridge, Impasug-ong",
        ],
    },
    ResearchedDestination {
        slug: "pinaanan-bridge",
        title: "Pinaanan Bridge",
        summary: "Backcountry interior bridge crossing along rural routes toward Barangay Dumalaguing (pending site access verification).",
        description: "Pinaanan Bridge is a rustic interior river crossing along backcountry roads used by 4x4 vehicles and habal-habal riders traveling toward highland sites such as Barangay Dumalaguing in Impasug-ong. Kept unpublished pending direct verification of current bridge condition and formal visitor stopover safety.",
        location: "Interior route toward Barangay Dumalaguing, Impasug-ong, Bukidnon",
        category: "Backcountry Landmark",
        activities: "Brief 4x4 or habal-habal transit stopover",
        accessibility: "Rough interior road crossing; condition varies with river levels and maintenance.",
        transportation: "4x4 vehicle or habal-habal",
        safety_reminders: "Verify current road and bridge passability locally before routing tours across interior river crossings.",
        entrance_information: "Unverified formal visitor management; held in draft until access safety and local authorization are confirmed.",
        published: false,
        verification_status: "pending_operator_verification",
        verification_notes: "Confirmed in Impasug-ong travel routes, but held unpublished until bridge passability and stopover safety are formally verified.",
        sources: &["travelfeed.com — Impasug-ong backcountry transit stopover reference (Pinaanan Bridge)"],
    },
    ResearchedDestination {
        slug: "impasugong-atv-adventure",
        title: "Impasugong ATV Adventure",
        summary: "Private off-road ATV trail activity near Impasug-ong plantation tracks (pending individual operator verification).",
        description: "Impasugong ATV Adventure refers to commercial off-road all-terrain vehicle trail rides operating near Impasug-ong staging areas and surrounding countryside dirt tracks. Stored as an unpublished draft until specific operator permits, trail boundaries, and safety equipment protocols are individually verified.",
        location: "Poblacion / Sayre Highway staging corridor, Impasug-ong, Bukidnon",
        category: "Outdoor Adventure Activity",
        activities: "Guided off-road ATV trail riding",
        accessibility: "Staging areas accessible from Sayre Highway; requires operator briefing and protective gear.",
        transportation: "Own vehicle, van, or habal-habal to operator staging point",
        safety_reminders: "Confirm helmet/gear provision, age requirements, and authorized trail routes directly with the operator.",
        entrance_information: "Private commercial activity; held unpublished until specific operator authorization is verified by administrators.",
        published: false,
        verification_status: "pending_operator_verification",
        verification_notes: "Confirmed operating in Impasug-ong, but held unpublished until specific private operator authorization is verified.",
        sources: &["rjdexplorer.com — Impasug-ong ATV trail activity overview"],
    },
];

pub async fn seed_impasugong_destinations(db: &Database) -> laravel::Result<usize> {
    let collection = db.collection::<Document>("destinations");
    let _ = collection
        .create_index(
            mongodb::IndexModel::builder()
                .keys(doc! { "slug": 1 })
                .options(mongodb::options::IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await;

    let mut count = 0;
    for item in IMPASUGONG_DESTINATIONS {
        let sources: Vec<mongodb::bson::Bson> = item
            .sources
            .iter()
            .map(|s| mongodb::bson::Bson::String((*s).to_owned()))
            .collect();
        let norm_name = normalize_place_name(item.title);
        let norm_loc = normalize_location(item.location);
        let insert_doc = doc! {
            "slug": item.slug,
            "title": item.title,
            "normalized_name": &norm_name,
            "normalized_location": &norm_loc,
            "summary": item.summary,
            "description": item.description,
            "location": item.location,
            "category": item.category,
            "activities": item.activities,
            "accessibility": item.accessibility,
            "transportation": item.transportation,
            "safety_reminders": item.safety_reminders,
            "entrance_information": item.entrance_information,
            "published": item.published,
            "archived": false,
            "closed": false,
            "verification_status": item.verification_status,
            "verification_notes": item.verification_notes,
            "source_references": sources,
            "last_verified_date": VERIFIED_DATE,
            "created_by": "system:impasugong-research",
            "updated_at": VERIFIED_DATE,
        };
        collection
            .update_one(doc! { "slug": item.slug }, doc! { "$setOnInsert": insert_doc })
            .upsert(true)
            .await
            .map_err(|error| {
                tracing::error!(%error, slug = item.slug, "Failed seeding Impasug-ong destination");
                laravel::abort(503)
            })?;
        count += 1;
    }
    Ok(count)
}
