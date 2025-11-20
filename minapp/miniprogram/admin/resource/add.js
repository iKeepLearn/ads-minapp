import {
    request,
    isAdmin,
    checkData,
    uploadFile
} from '../../utils/util.js'
Page({
    data: {
        currentData: [],
        page: 0,
    },



    async onShow() {
        const canEnter = await isAdmin()
        this.setData({
            isAdmin: canEnter
        })
        this.getCategoryList()
        this.getFileType()
    },

    async getCategoryList() {
        try {
            const category = await request('resource/category')

            this.setData({
                category
            })
        } catch (err) {}
    },

    selecteCategory(e) {
        const index = e.detail.value * 1
        const selectedCategory = this.data.category[index]
        const selectedCategoryName = selectedCategory.name
        const id = selectedCategory.id
        this.setData({
            selectedCategoryName,
            selectedCategory,
            id
        })
    },

    async getFileType() {
        try {
            const fileType = await request('resource/file_type')

            this.setData({
                fileType
            })
        } catch (err) {}
    },

    selecteFileType(e) {
        const index = e.detail.value * 1
        const selectedFileType = this.data.fileType[index]
        const selectedFileTypeName = selectedFileType.name
        const id = selectedFileType.id
        this.setData({
            selectedFileTypeName,
            selectedFileType,
            id
        })
    },


    inputName(e) {
        this.setData({
            name: e.detail.value
        })
    },

    async uploadDoc() {
        const {
            name,
            selectedCategory,
            selectedFileType
        } = this.data
        const rules = {
            name: {
                required: true,
                message: "请输入资源名称"
            },
            selectedCategory: {
                required: true,
                message: "请选择资源分类"
            },
            selectedFileType: {
                required: true,
                message: "请选择文件类型"
            }
        }
        const checked = checkData(rules, {
            name,
            selectedCategory,
            selectedFileType
        })
        if (!!!checked) {
            return
        }
        const self = this
        wx.chooseMessageFile({
            count: 1,
            type: 'file',
            success(res) {
                wx.showLoading({
                    title: '上传中...',
                    mask: true
                })
                const tempFile = res.tempFiles[0]
                uploadFile(tempFile.path)
                    .then(({
                        result
                    }) => {
                        self.addDoc(result)
                        wx.hideLoading()
                    })
            },
            fail(err) {
                console.log('choose file err', err)
                wx.hideLoading()
            }
        })

    },

    async addDoc(e) {
        wx.showLoading({
            title: '处理中...',
            mask: true
        })
        const {
            name,
            selectedCategory,
            selectedFileType
        } = this.data
        const {
            fileName,
            fileSizeReadable
        } = e
        const data = {
            name,
            category_id: selectedCategory.id,
            file_type_id: selectedFileType.id,
            file_id: fileName,
            file_size: fileSizeReadable
        }
        try {
            const result = await request('resource', data, 'POST')
            wx.showToast({
                title: '添加成功',
            })
            this.reset()
        } catch (err) {} finally {
            wx.hideLoading()
        }
    },
    reset() {
        this.setData({
            name: '',
            selectedCategoryName: '',
            selectedFileTypeName: '',
            selectedCategory: null,
            selectedFileType: null
        })
    }

})