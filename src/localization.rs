use crate::models::Language;

pub struct Localization {
    pub current_lang: Language,
}

impl Localization {
    pub fn new(lang: Language) -> Self {
        Self { current_lang: lang }
    }

    pub fn get(&self, key: &str) -> String {
        match (&self.current_lang, key) {
            // Main UI
            (Language::English, "app_title") => "🔐 GreenKey".to_string(),
            (Language::Vietnamese, "app_title") => "🔐 GreenKey".to_string(),

            // Navigation
            (Language::English, "generate") => "🎲".to_string(),
            (Language::Vietnamese, "generate") => "🎲".to_string(),
            (Language::English, "history") => "📝".to_string(),
            (Language::Vietnamese, "history") => "📝".to_string(),
            (Language::English, "analytics") => "📊".to_string(),
            (Language::Vietnamese, "analytics") => "📊".to_string(),
            (Language::English, "settings") => "⚙️".to_string(),
            (Language::Vietnamese, "settings") => "⚙️".to_string(),

            // Generate View
            (Language::English, "random") => "🎲 Random".to_string(),
            (Language::Vietnamese, "random") => "🎲 Ngẫu nhiên".to_string(),
            (Language::English, "passphrase") => "📝 Words".to_string(),
            (Language::Vietnamese, "passphrase") => "📝 Cụm từ".to_string(),
            (Language::English, "pattern") => "🔤 Pattern".to_string(),
            (Language::Vietnamese, "pattern") => "🔤 Mẫu".to_string(),
            (Language::English, "memorable") => "🧠 Memorable".to_string(),
            (Language::Vietnamese, "memorable") => "🧠 Dễ nhớ".to_string(),

            (Language::English, "label") => "Label:".to_string(),
            (Language::Vietnamese, "label") => "Nhãn:".to_string(),
            (Language::English, "keyword") => "Keyword:".to_string(),
            (Language::Vietnamese, "keyword") => "Từ khóa:".to_string(),
            (Language::English, "length") => "Length".to_string(),
            (Language::Vietnamese, "length") => "Độ dài".to_string(),
            (Language::English, "words") => "Words".to_string(),
            (Language::Vietnamese, "words") => "Từ".to_string(),
            (Language::English, "separator") => "Separator:".to_string(),
            (Language::Vietnamese, "separator") => "Ký tự phân cách:".to_string(),
            (Language::English, "capitalize") => "Capitalize".to_string(),
            (Language::Vietnamese, "capitalize") => "Viết hoa".to_string(),
            (Language::English, "pattern_input") => "Pattern:".to_string(),
            (Language::Vietnamese, "pattern_input") => "Mẫu:".to_string(),
            (Language::English, "pattern_help") => {
                "L=Upper, l=lower, d=digit, s=symbol, others=literal".to_string()
            }
            (Language::Vietnamese, "pattern_help") => {
                "L=Hoa, l=thường, d=số, s=ký tự, khác=nguyên văn".to_string()
            }

            (Language::English, "generate_password") => "Generate Password".to_string(),
            (Language::Vietnamese, "generate_password") => "Tạo mật khẩu".to_string(),
            (Language::English, "generate_passphrase") => "Generate Passphrase".to_string(),
            (Language::Vietnamese, "generate_passphrase") => "Tạo cụm từ".to_string(),
            (Language::English, "generate_pattern") => "Generate from Pattern".to_string(),
            (Language::Vietnamese, "generate_pattern") => "Tạo từ mẫu".to_string(),
            (Language::English, "generate_memorable") => "Generate Memorable".to_string(),
            (Language::Vietnamese, "generate_memorable") => "Tạo dễ nhớ".to_string(),
            (Language::English, "generated_instantly") => "✨ Generated instantly".to_string(),
            (Language::Vietnamese, "generated_instantly") => "✨ Tạo ngay lập tức".to_string(),

            (Language::English, "result") => "Result:".to_string(),
            (Language::Vietnamese, "result") => "Kết quả:".to_string(),
            (Language::English, "toggle_visibility") => "Toggle visibility".to_string(),
            (Language::Vietnamese, "toggle_visibility") => "Ẩn/hiện".to_string(),
            (Language::English, "copy") => "Copy".to_string(),
            (Language::Vietnamese, "copy") => "Sao chép".to_string(),
            (Language::English, "strength") => "Strength:".to_string(),
            (Language::Vietnamese, "strength") => "Độ mạnh:".to_string(),
            (Language::English, "copied") => "✅ Copied!".to_string(),
            (Language::Vietnamese, "copied") => "✅ Đã sao chép!".to_string(),

            // Strength levels
            (Language::English, "very_weak") => "Very Weak".to_string(),
            (Language::Vietnamese, "very_weak") => "Rất yếu".to_string(),
            (Language::English, "weak") => "Weak".to_string(),
            (Language::Vietnamese, "weak") => "Yếu".to_string(),
            (Language::English, "fair") => "Fair".to_string(),
            (Language::Vietnamese, "fair") => "Trung bình".to_string(),
            (Language::English, "good") => "Good".to_string(),
            (Language::Vietnamese, "good") => "Tốt".to_string(),
            (Language::English, "excellent") => "Excellent".to_string(),
            (Language::Vietnamese, "excellent") => "Xuất sắc".to_string(),

            // History View
            (Language::English, "favorites_only") => "Favorites only".to_string(),
            (Language::Vietnamese, "favorites_only") => "Chỉ yêu thích".to_string(),
            (Language::English, "clear_all") => "Clear all".to_string(),
            (Language::Vietnamese, "clear_all") => "Xóa tất cả".to_string(),
            (Language::English, "no_entries") => "No entries found".to_string(),
            (Language::Vietnamese, "no_entries") => "Không tìm thấy mục nào".to_string(),

            // Analytics View
            (Language::English, "analytics_title") => "📊 Analytics".to_string(),
            (Language::Vietnamese, "analytics_title") => "📊 Phân tích".to_string(),
            (Language::English, "total_passwords") => "Total Passwords".to_string(),
            (Language::Vietnamese, "total_passwords") => "Tổng mật khẩu".to_string(),
            (Language::English, "favorites") => "Favorites".to_string(),
            (Language::Vietnamese, "favorites") => "Yêu thích".to_string(),
            (Language::English, "avg_strength") => "Avg Strength".to_string(),
            (Language::Vietnamese, "avg_strength") => "Độ mạnh TB".to_string(),
            (Language::English, "strength_distribution") => "🔒 Strength Distribution".to_string(),
            (Language::Vietnamese, "strength_distribution") => "🔒 Phân bố độ mạnh".to_string(),
            (Language::English, "recent_activity") => "🕐 Recent Activity".to_string(),
            (Language::Vietnamese, "recent_activity") => "🕐 Hoạt động gần đây".to_string(),

            // Settings View
            (Language::English, "settings_title") => "⚙️ Settings".to_string(),
            (Language::Vietnamese, "settings_title") => "⚙️ Cài đặt".to_string(),
            (Language::English, "appearance") => "🎨 Appearance".to_string(),
            (Language::Vietnamese, "appearance") => "🎨 Giao diện".to_string(),
            (Language::English, "behavior") => "🔧 Behavior".to_string(),
            (Language::Vietnamese, "behavior") => "🔧 Hành vi".to_string(),
            (Language::English, "character_options") => "🔤 Default Character Options".to_string(),
            (Language::Vietnamese, "character_options") => "🔤 Tùy chọn ký tự mặc định".to_string(),
            (Language::English, "language") => "Language:".to_string(),
            (Language::Vietnamese, "language") => "Ngôn ngữ:".to_string(),
            (Language::English, "theme") => "Theme:".to_string(),
            (Language::Vietnamese, "theme") => "Chủ đề:".to_string(),
            (Language::English, "dark") => "Dark".to_string(),
            (Language::Vietnamese, "dark") => "Tối".to_string(),
            (Language::English, "light") => "Light".to_string(),
            (Language::Vietnamese, "light") => "Sáng".to_string(),
            (Language::English, "auto") => "Auto".to_string(),
            (Language::Vietnamese, "auto") => "Tự động".to_string(),
            (Language::English, "show_strength") => "Show strength indicator".to_string(),
            (Language::Vietnamese, "show_strength") => "Hiển thị độ mạnh".to_string(),
            (Language::English, "compact_mode") => "Compact mode".to_string(),
            (Language::Vietnamese, "compact_mode") => "Chế độ gọn".to_string(),
            (Language::English, "auto_copy") => "Auto-copy generated passwords".to_string(),
            (Language::Vietnamese, "auto_copy") => "Tự động sao chép mật khẩu".to_string(),
            (Language::English, "auto_clear") => "Auto-clear passwords".to_string(),
            (Language::Vietnamese, "auto_clear") => "Tự động xóa mật khẩu".to_string(),
            (Language::English, "clear_after") => "Clear after (seconds)".to_string(),
            (Language::Vietnamese, "clear_after") => "Xóa sau (giây)".to_string(),
            (Language::English, "default_length") => "Default password length".to_string(),
            (Language::Vietnamese, "default_length") => "Độ dài mật khẩu mặc định".to_string(),
            (Language::English, "uppercase") => "Uppercase (A-Z)".to_string(),
            (Language::Vietnamese, "uppercase") => "Chữ hoa (A-Z)".to_string(),
            (Language::English, "lowercase") => "Lowercase (a-z)".to_string(),
            (Language::Vietnamese, "lowercase") => "Chữ thường (a-z)".to_string(),
            (Language::English, "numbers") => "Numbers (0-9)".to_string(),
            (Language::Vietnamese, "numbers") => "Số (0-9)".to_string(),
            (Language::English, "symbols") => "Symbols".to_string(),
            (Language::Vietnamese, "symbols") => "Ký tự đặc biệt".to_string(),
            (Language::English, "exclude_ambiguous") => "Exclude ambiguous".to_string(),
            (Language::Vietnamese, "exclude_ambiguous") => "Loại trừ ký tự mơ hồ".to_string(),
            (Language::English, "exclude_similar") => "Exclude similar".to_string(),
            (Language::Vietnamese, "exclude_similar") => "Loại trừ ký tự tương tự".to_string(),
            (Language::English, "save_settings") => "💾 Save Settings".to_string(),
            (Language::Vietnamese, "save_settings") => "💾 Lưu cài đặt".to_string(),
            (Language::English, "reset_defaults") => "🔄 Reset to Defaults".to_string(),
            (Language::Vietnamese, "reset_defaults") => "🔄 Đặt lại mặc định".to_string(),
            (Language::English, "english") => "English".to_string(),
            (Language::Vietnamese, "english") => "Tiếng Anh".to_string(),
            (Language::English, "vietnamese") => "Tiếng Việt".to_string(),
            (Language::Vietnamese, "vietnamese") => "Tiếng Việt".to_string(),

            (Language::English, "clear_all_data") => "🗑️ CLEAR ALL DATA".to_string(),
            (Language::Vietnamese, "clear_all_data") => "🗑️ XÓA TOÀN BỘ DỮ LIỆU".to_string(),
            (Language::English, "confirm_delete_title") => "⚠️ WARNING".to_string(),
            (Language::Vietnamese, "confirm_delete_title") => "⚠️ CẢNH BÁO".to_string(),
            (Language::English, "confirm_delete_msg1") => {
                "Are you sure you want to delete ALL data?".to_string()
            }
            (Language::Vietnamese, "confirm_delete_msg1") => {
                "Bạn có chắc chắn muốn xóa TOÀN BỘ dữ liệu?".to_string()
            }
            (Language::English, "confirm_delete_msg2") => {
                "This action CANNOT be undone!".to_string()
            }
            (Language::Vietnamese, "confirm_delete_msg2") => {
                "Hành động này KHÔNG THỂ HOÀN TÁC!".to_string()
            }
            (Language::English, "cancel") => "❌ Cancel".to_string(),
            (Language::Vietnamese, "cancel") => "❌ Hủy".to_string(),
            (Language::English, "delete_all") => "🗑️ DELETE ALL".to_string(),
            (Language::Vietnamese, "delete_all") => "🗑️ XÓA TẤT CẢ".to_string(),

            _ => key.to_string(), // Fallback to key if not found
        }
    }
}
